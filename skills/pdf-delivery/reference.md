# PDF delivery: checklists and PdfCraft's tools

## For print

- Page size as ordered (A4 210 × 297 mm, Letter 8.5 × 11 in) and, if the printer asks, 3 mm bleed
  (`page_set_box {box: "bleed"}`) — bleed has to be in the source export (DesignCraft, VectorCraft).
- Every font embedded (`doc_info` → fonts); images at 300 ppi at print size in the source.
- PDF/A-2b when the printer or an archive asks: `pdfa_verify`, then `pdfa_convert` on a copy.
- No passwords on press files.

## For the screen and email

- Under ~10 MB: `doc_reduce` (images above 225 ppi → 150 ppi) or `doc_optimize {preset: "mobile"}`.
- Bookmarks, page labels, clickable links (`links_from_urls`), Title in `doc_set_info` (it is what the
  viewer's title bar shows).
- Opens at page 1, fit page.

## Names

`<project>_<what>_v<N>.pdf`, the email copy `…_email.pdf`, a protected one `…_protected.pdf`.
Never the same name as a source.

## Tools used here (headless `pdfcraft-cli mcp`, in the task folder)

| goal | tool |
|---|---|
| open / save | `doc_open {path}`, `doc_save {doc, path}`, `doc_close {doc}` |
| combine and order | `doc_combine {paths, out}`, `page_insert_file`, `page_move`, `page_rotate`, `page_delete`, `page_extract`, `doc_split` |
| navigate | `bookmark_add`, `bookmark_from_structure`, `page_number`, `doc_header_footer`, `link_add`, `links_from_urls` |
| info | `doc_set_info`, `doc_info` (fonts, security, page sizes) |
| check and look | `page_render`, `render_preview`, `pdfa_verify`, `accessibility_check`, `doc_compare` |
| size | `doc_reduce`, `doc_optimize` |
| security (only on request) | `doc_protect`, `doc_unprotect`, `redact_*`, `doc_remove_hidden` |
| export | `doc_export_images {folder, format, dpi}`, `doc_export_office {path}` (docx, pptx, html, rtf, md) |

Every write replaces a file of the same name without asking — always a new name.
