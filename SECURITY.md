# Security Policy

**oPDF (TH Document Craft)** is an independent downstream fork of PdfCraft maintained at [`namkangwaan/DocCraftTH`](https://github.com/namkangwaan/DocCraftTH).

## Reporting a Vulnerability or Bug

- **Internal department users:** Report issues through your agency's internal form or maintainer contact channel. Do not open public GitHub issues with government PDFs, screenshots containing document contents, logs from `%APPDATA%\PdfCraft\data\logs\`, or `config.toml`.
- **Maintainer triage:** The maintainer reviews and strips any sensitive details before opening a sanitized issue on [`namkangwaan/DocCraftTH`](https://github.com/namkangwaan/DocCraftTH) or using GitHub private vulnerability reporting.
- **One-way upstream rule:** Do not file issues, pull requests, or comments on upstream (`storytold/pdfcraft`) for this fork.

## Supported Versions & Security Updates

- Only the latest `0.23.x+dth.N` release on `main` receives updates.
- Normal releases follow a **quarterly** cadence. Security fixes affecting PDF parsing or opening untrusted files are synced one-way from upstream (`storytold/pdfcraft`) and released out-of-band as urgent updates.
