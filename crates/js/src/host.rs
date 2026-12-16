use super::model::{DocInfo, FieldState, FieldType, Request};
use super::run::MAX_ARRAY_LENGTH;
use super::{
    Arc, BTreeSet, Context, FunctionObjectBuilder, JsArray, JsError, JsFunction, JsNativeError, JsResult, JsString, JsValue, Message, NativeFunction,
    RefCell, xfa,
};

pub(crate) struct Host {
    pub(crate) event_name: String,
    pub(crate) fields: Arc<Vec<FieldState>>,
    pub(crate) icons: Vec<(super::JsObject, u64)>,
    pub(crate) objects: std::collections::HashMap<(String, Option<u64>, u64), super::JsObject>,
    pub(crate) field_keys: std::collections::HashSet<(String, Option<u64>, u64)>,
    pub(crate) changed: BTreeSet<usize>,
    pub(crate) formatted: BTreeSet<usize>,
    pub(crate) alerts: Vec<Message>,
    pub(crate) console: Vec<String>,
    pub(crate) requests: Vec<Request>,
    pub(crate) doc: DocInfo,
    pub(crate) calculations: Vec<(usize, String)>,
    pub(crate) calculate_depth: usize,
    pub(crate) calculation_evaluations: usize,
    pub(crate) calculation_limit_exceeded: bool,
    pub(crate) calculation_work: usize,
    pub(crate) current_event: JsValue,
    pub(crate) reset_calls: usize,
    pub(crate) reset_limit_exceeded: bool,
    /// Bytes of text kept in alerts, console lines and requests, against [`xfa::MAX_PAYLOAD`].
    pub(crate) kept: usize,
    /// Bytes of text the script has added to the fields' values and colours, net of what it
    /// replaced, against [`xfa::MAX_PAYLOAD`]: each assignment alone is capped, so without this
    /// many fields could each hold a maximal array.
    pub(crate) retained: usize,
    /// Alerts, console lines and requests the limits left out.
    pub(crate) dropped: usize,
    /// Layers a script turned on or off (`ocg.state`), by their places in [`DocInfo::layers`].
    pub(crate) layers_changed: BTreeSet<usize>,
}

impl Host {
    /// Room for `bytes` more bytes of kept text: charged when there is, a drop counted when not.
    fn room(&mut self, bytes: usize) -> bool {
        match self.kept.checked_add(bytes).filter(|k| *k <= xfa::MAX_PAYLOAD) {
            Some(k) => {
                self.kept = k;
                true
            }
            None => {
                self.dropped = self.dropped.saturating_add(1);
                false
            }
        }
    }

    /// Keep message `m`, its text and title charged to the run's byte budget, up to
    /// [`xfa::MAX_ALERTS`] messages.
    pub(crate) fn alert(&mut self, m: Message) {
        if self.alerts.len() >= xfa::MAX_ALERTS {
            self.dropped = self.dropped.saturating_add(1);
        } else if self.room(m.bytes()) {
            self.alerts.push(m);
        }
    }

    pub(crate) fn print(&mut self, m: String) {
        if self.console.len() >= xfa::MAX_CONSOLE {
            self.dropped = self.dropped.saturating_add(1);
        } else if self.room(m.len()) {
            self.console.push(m);
        }
    }

    /// Record `r`, its names and URLs cut to a message's length, up to [`xfa::MAX_EFFECTS`]
    /// requests and the run's byte budget.
    ///
    /// Safe mode (on unless a test turns it off) is the only gate for a script that would leave
    /// the document: open a web page, submit the form, send mail, print, or open a file. A click
    /// or the console still records the request, so the viewer can ask before it acts. Every
    /// other event is the file acting on its own, and the request becomes a notice instead.
    pub(crate) fn request(&mut self, r: Request) -> bool {
        if self.requests.len() >= xfa::MAX_EFFECTS {
            self.dropped = self.dropped.saturating_add(1);
            return false;
        }
        let r = match r {
            Request::Reset(names) => Request::Reset(names.into_iter().map(xfa::clip).collect()),
            Request::LaunchUrl(u) => Request::LaunchUrl(xfa::clip(u)),
            Request::Submit(u) => Request::Submit(xfa::clip(u)),
            Request::Mail(u) => Request::Mail(xfa::clip(u)),
            Request::Focus(n) => Request::Focus(xfa::clip(n)),
            Request::OpenDoc(p) => Request::OpenDoc(xfa::clip(p)),
            // Template names are looked up exactly, so they are never clipped: a cut name could
            // name another template. Their whole length is charged below.
            Request::FocusField { name, object_id } => Request::FocusField { name: xfa::clip(name), object_id },
            other => other,
        };
        if self.doc.document_safe
            && !user_asked(&self.event_name)
            && let Some((alert, console)) = blocked_outbound(&r)
        {
            self.alert(Message::plain(alert));
            self.print(console);
            return false;
        }
        let bytes = match &r {
            Request::Reset(names) => names.iter().fold(0usize, |n, s| n.saturating_add(s.len()).saturating_add(std::mem::size_of::<String>())),
            Request::LaunchUrl(u) | Request::Submit(u) | Request::Mail(u) | Request::Focus(u) | Request::OpenDoc(u) => u.len(),
            Request::SpawnTemplate { name, .. } | Request::SetTemplateHidden { name, .. } | Request::OpenAttachment { name, .. } => name.len(),
            Request::FocusField { name, .. } => name.len(),
            _ => 0,
        };
        let kept = self.room(bytes);
        if kept {
            self.requests.push(r);
        }
        kept
    }
}

/// A click or the console is the user asking. Page open, calculate, format, validate, keystroke,
/// focus and timers run because the file said so.
fn user_asked(event: &str) -> bool {
    matches!(event, "Mouse Up" | "Mouse Down" | "Console" | "click")
}

/// Safe mode's notice for a request that would leave the document, and a console line.
/// The print and file lines keep the words the field-script checks already look for.
fn blocked_outbound(request: &Request) -> Option<(&'static str, String)> {
    let alert = match request {
        Request::LaunchUrl(_) => "Safe mode blocked opening a web page from this document.",
        Request::Submit(_) => "Safe mode blocked submitting this form.",
        Request::Mail(_) => "Safe mode blocked sending email from this document.",
        Request::Print => "Safe mode blocked printing from this document.",
        Request::OpenDoc(_) => "Safe mode blocked opening a file from this document.",
        Request::OpenAttachment { .. } => "Safe mode blocked opening an attached file from this document.",
        _ => return None,
    };
    let console = match request {
        Request::Print => "Print requested by an automatic script was ignored; use a button or the JavaScript console to print".to_string(),
        Request::OpenDoc(path) => format!(
            "Safe mode blocked opening a file. A field script asked to open the document {path}; only a button, a link or the console may open another document"
        ),
        Request::OpenAttachment { name, .. } => format!(
            "Safe mode blocked opening an attached file. A field script asked to open the attached file {name}; only a button may open an attached file"
        ),
        Request::LaunchUrl(address) | Request::Submit(address) | Request::Mail(address) => format!("{alert} It asked for {address}"),
        _ => alert.to_string(),
    };
    Some((alert, console))
}

/// What [`admit_outbound`] kept after [`Host::request`].
pub struct Admitted {
    pub requests: Vec<Request>,
    pub alerts: Vec<Message>,
    pub console: Vec<String>,
}

/// Run `request` through [`Host::request`]. Callers that turn another script effect into a
/// [`Request`] (XFA included) use this so there is no second copy of the safe-mode rule.
pub fn admit_outbound(document_safe: bool, event_name: &str, request: Request) -> Admitted {
    let mut host = Host {
        event_name: event_name.to_string(),
        fields: Arc::new(Vec::new()),
        icons: Vec::new(),
        objects: Default::default(),
        field_keys: Default::default(),
        changed: BTreeSet::new(),
        formatted: BTreeSet::new(),
        alerts: Vec::new(),
        console: Vec::new(),
        requests: Vec::new(),
        doc: DocInfo { document_safe, ..DocInfo::default() },
        calculations: Vec::new(),
        calculate_depth: 0,
        calculation_evaluations: 0,
        calculation_limit_exceeded: false,
        calculation_work: 0,
        current_event: JsValue::undefined(),
        reset_calls: 0,
        reset_limit_exceeded: false,
        kept: 0,
        retained: 0,
        dropped: 0,
        layers_changed: BTreeSet::new(),
    };
    host.request(request);
    Admitted { requests: host.requests, alerts: host.alerts, console: host.console }
}

pub(crate) type Shared = RefCell<Host>;

/// The host state, installed before scripts run.
pub(crate) fn host(ctx: &Context) -> JsResult<&Shared> {
    ctx.get_data::<Shared>().ok_or_else(|| error("the script host is not set up"))
}

pub(crate) fn s(v: &str) -> JsValue {
    JsValue::from(JsString::from(v))
}

pub(crate) fn text(v: &JsValue, ctx: &mut Context) -> JsResult<String> {
    if v.is_undefined() || v.is_null() {
        return Ok(String::new());
    }
    Ok(v.to_string(ctx)?.to_std_string_escaped())
}

/// [`text`] cut to a message's length ([`xfa::clip`]), without first copying all of a longer
/// string.
pub(crate) fn text_line(v: &JsValue, ctx: &mut Context) -> JsResult<String> {
    if v.is_undefined() || v.is_null() {
        return Ok(String::new());
    }
    let js = v.to_string(ctx)?;
    // Two UTF-16 units per character at most: the clip still sees more than a line's worth.
    let keep = xfa::MAX_LINE.saturating_add(1).saturating_mul(2);
    let js = if js.len() > keep { js.get(..keep).unwrap_or_default() } else { js };
    Ok(xfa::clip(js.to_std_string_escaped()))
}

pub(crate) fn arg(args: &[JsValue], i: usize) -> JsValue {
    args.get(i).cloned().unwrap_or_default()
}

pub(crate) fn error(msg: impl Into<String>) -> JsError {
    JsNativeError::typ().with_message(msg.into()).into()
}

/// A JavaScript number for a text value that reads as one, as Acrobat's `field.value` gives.
pub(crate) fn as_number(t: &str) -> Option<f64> {
    let t = t.trim();
    if t.is_empty() || t.starts_with('+') || t.len() > 1 && t.starts_with('0') && !t.starts_with("0.") {
        return None;
    }
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}

pub(crate) fn function(ctx: &mut Context, f: NativeFunction) -> JsFunction {
    FunctionObjectBuilder::new(ctx.realm(), f).build()
}

/// Format exactly the escaped UTF-8 representation used by `text`, refusing a
/// write before it exceeds the remaining aggregate budget. No full Rust copy of
/// an oversized JavaScript string is made just to discover its byte length.
pub(crate) fn text_with_budget(v: &JsValue, ctx: &mut Context, remaining: usize, limit_error: &str) -> JsResult<String> {
    use std::fmt::Write;
    if v.is_undefined() || v.is_null() {
        return Ok(String::new());
    }
    let js = v.to_string(ctx)?;
    let exceeded = || error(limit_error);
    // Every UTF-16 unit contributes at least one byte in the escaped UTF-8 output.
    if js.len() > remaining {
        return Err(exceeded());
    }
    struct BoundedText {
        text: String,
        limit: usize,
    }
    impl std::fmt::Write for BoundedText {
        fn write_str(&mut self, text: &str) -> std::fmt::Result {
            if self.text.len().checked_add(text.len()).is_none_or(|len| len > self.limit) {
                return Err(std::fmt::Error);
            }
            self.text.push_str(text);
            Ok(())
        }
    }
    let mut out = BoundedText { text: String::new(), limit: remaining };
    write!(&mut out, "{}", js.display_escaped()).map_err(|_| exceeded())?;
    Ok(out.text)
}

pub(crate) fn strings(v: &JsValue, ctx: &mut Context) -> JsResult<Vec<String>> {
    if let Some(o) = v.as_object()
        && o.is_array()
    {
        let a = JsArray::from_object(o.clone())?;
        let n = a.length(ctx)?;
        if n > MAX_ARRAY_LENGTH {
            return Err(error(format!("array length exceeds {MAX_ARRAY_LENGTH}")));
        }
        let mut out = Vec::new();
        let mut remaining = xfa::MAX_PAYLOAD;
        for i in 0..n {
            let x = a.get(i, ctx)?;
            let value = text_with_budget(&x, ctx, remaining, "string array byte limit exceeded")?;
            remaining = remaining.saturating_sub(value.len());
            out.push(value);
        }
        return Ok(out);
    }
    Ok(if v.is_undefined() || v.is_null() {
        Vec::new()
    } else {
        vec![text_with_budget(v, ctx, xfa::MAX_PAYLOAD, "string array byte limit exceeded")?]
    })
}

pub(crate) fn colour(c: Option<&[String]>, ctx: &mut Context) -> JsValue {
    match c {
        None => JsArray::from_iter([s("T")], ctx).into(),
        Some(parts) => {
            let vals: Vec<JsValue> =
                parts.iter().enumerate().map(|(i, p)| if i == 0 { s(p) } else { JsValue::from(p.parse::<f64>().unwrap_or(0.0)) }).collect();
            JsArray::from_iter(vals, ctx).into()
        }
    }
}

// ── field objects ───────────────────────────────────────────────────────────────────────────

pub(crate) type FieldKey = (JsString, Option<u64>, u64);

/// PDF identities survive renames; name-only synthetic fields retain name lookup semantics.
pub(crate) fn field_cache_key(name: &str, id: Option<u64>, token: u64) -> (String, Option<u64>, u64) {
    (if id.is_some() { String::new() } else { name.to_string() }, id, token)
}

fn field_index(ctx: &Context, name: &FieldKey) -> JsResult<usize> {
    let n = name.0.to_std_string_escaped();
    host(ctx)?
        .borrow()
        .fields
        .iter()
        .position(|f| name.1.map_or(f.name == n, |id| f.object_id == Some(id) && f.instance_id == name.2))
        .ok_or_else(|| error(format!("no field named {n}")))
}

pub(crate) fn read(ctx: &Context, name: &FieldKey) -> JsResult<FieldState> {
    let i = field_index(ctx, name)?;
    Ok(host(ctx)?.borrow().fields[i].clone())
}

pub(crate) fn write(ctx: &Context, name: &FieldKey, change: impl FnOnce(&mut FieldState)) -> JsResult<()> {
    write_index(ctx, name, change).map(|_| ())
}

/// [`write`] a new value, which the field shows through its Format script, as it shows a
/// calculated one.
pub(crate) fn write_value(ctx: &Context, name: &FieldKey, vals: Vec<String>) -> JsResult<()> {
    let i = write_index(ctx, name, |f| f.value = vals)?;
    host(ctx)?.borrow_mut().formatted.insert(i);
    Ok(())
}

fn write_index(ctx: &Context, name: &FieldKey, change: impl FnOnce(&mut FieldState)) -> JsResult<usize> {
    let i = field_index(ctx, name)?;
    let mut h = host(ctx)?.borrow_mut();
    let field = Arc::make_mut(&mut h.fields).get_mut(i).ok_or_else(|| error("the field is no longer available"))?;
    change(field);
    h.changed.insert(i);
    Ok(i)
}

pub(crate) fn value_of(f: &FieldState, ctx: &mut Context) -> JsValue {
    match f.kind {
        FieldType::CheckBox | FieldType::RadioButton => s(f.value.first().map_or("Off", String::as_str)),
        FieldType::ListBox if f.value.len() > 1 => {
            let vals: Vec<JsValue> = f.value.iter().map(|v| s(v)).collect();
            JsArray::from_iter(vals, ctx).into()
        }
        _ => {
            let v = f.single();
            as_number(&v).map_or_else(|| s(&v), JsValue::from)
        }
    }
}

/// Bytes of text in `v`, counting each string's heap size and its handle.
pub(crate) fn text_bytes(v: &[String]) -> usize {
    v.iter().fold(0usize, |n, t| n.saturating_add(t.len()).saturating_add(std::mem::size_of::<String>()))
}

/// Charge the replacement of the text `old` selects from field `name` with `new_bytes` of text to
/// the run's retained-text budget; an assignment the budget has no room for is an error and
/// charges nothing.
pub(crate) fn charge(ctx: &Context, name: &FieldKey, old: impl FnOnce(&FieldState) -> usize, new_bytes: usize) -> JsResult<()> {
    let i = field_index(ctx, name)?;
    let mut h = host(ctx)?.borrow_mut();
    let freed = old(&h.fields[i]);
    let total = h.retained.saturating_sub(freed).saturating_add(new_bytes);
    if total > xfa::MAX_PAYLOAD {
        return Err(error(format!("the fields' values and colours hold more than {} bytes of text", xfa::MAX_PAYLOAD)));
    }
    h.retained = total;
    Ok(())
}

pub(crate) fn kind_of(ctx: &Context, name: &FieldKey) -> JsResult<FieldType> {
    let i = field_index(ctx, name)?;
    Ok(host(ctx)?.borrow().fields[i].kind)
}

/// What a field of `kind` keeps of the values assigned to it.
pub(crate) fn value_for(kind: FieldType, vals: Vec<String>) -> Vec<String> {
    match kind {
        FieldType::CheckBox | FieldType::RadioButton => vals.into_iter().filter(|v| v != "Off" && !v.is_empty()).take(1).collect(),
        FieldType::ListBox => vals,
        _ => vals.into_iter().take(1).collect(),
    }
}

pub(crate) fn set_value(f: &mut FieldState, vals: Vec<String>) {
    f.value = value_for(f.kind, vals);
}

#[cfg(test)]
mod string_budget_review_tests {
    use super::*;
    #[test]
    fn escaped_text_budget_counts_exact_utf8_bytes() {
        let mut ctx = Context::default();
        for (script, bytes) in [("'ascii'", 5), ("'é'", 2), ("'😀'", 4), ("'\\uD800'", 6)] {
            let value = ctx.eval(boa_engine::Source::from_bytes(script)).unwrap();
            let expected = text(&value, &mut ctx).unwrap();
            assert_eq!(expected.len(), bytes);
            assert_eq!(text_with_budget(&value, &mut ctx, bytes, "text limit").unwrap(), expected);
            assert!(text_with_budget(&value, &mut ctx, bytes - 1, "text limit").is_err());
        }
        assert_eq!(text_with_budget(&JsValue::null(), &mut ctx, 0, "text limit").unwrap(), "");
    }
}
