<p align="center">
  <img src="assets/app-icon/pdfmaster-icon.png" width="128" height="128" alt="PDFMASTER icon">
</p>

<h1 align="center">PDFMASTER</h1>

<p align="center">
  <b>A modern, open-source PDF workbench built in pure Rust with a Swiss Minimal interface.</b><br>
  Read, edit, organize, annotate, sign, convert, and secure PDFs in a fast, native desktop app.<br>
  Windows · macOS · Linux
</p>

---

## Features

- **Read & Navigate**: Multi-tab reader, zoom controls, bookmarks, full-text search, and side-by-side document comparison.
- **Edit & Content**: Edit text and images, crop pages, manage fonts and colors, and add watermarks or backgrounds.
- **Organize Pages**: Merge, split, extract, rotate, delete, reorder pages, and apply Bates numbering.
- **Annotate & Comment**: Highlights, notes, stamps, measurement tools, and XFDF support.
- **Forms & E-Sign**: Fill AcroForms / XFA forms and apply digital/electronic signatures.
- **Security & Optimize**: Password protection, permanent redaction, and PDF compression.
- **Convert & OCR**: Optical Character Recognition (OCR), export to Word/RTF/images, preflight, and accessibility checks.
- **Languages**: Full multi-language support including **Arabic (RTL)** and English.

## Build from Source

```bash
cargo build --release -p pdfmaster
```

## Releases

Automated builds for **Windows**, **macOS**, and **Linux** are configured via GitHub Actions in `.github/workflows/release-pdfmaster.yml`.

## License

Dual-licensed under **MIT OR Apache-2.0**.
