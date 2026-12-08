---
name: pdf-delivery
description: Make the final PDF in PdfCraft (it works without its window, on files in the task folder) - combine exported PDFs and images in order, page numbers and labels, bookmarks, title and author, links, a smaller copy for email, PDF/A when asked, a password only when asked - checked page by page and handed over with a clear name. Use it when the user asks for a final, combined, print or email PDF, a press PDF check, a PDF portfolio or proposal pack, or when another skill hands over a PDF.
---

# PDF delivery

The PDF is often the only thing the client opens. It has to open fast, read in the right order,
and look exactly like the source.

## Steps

1. **Collect** the parts in the task or session folder: PDFs exported from DeckCraft, WordCraft,
   DesignCraft, VectorCraft or CADCraft, and images. PdfCraft sees only that folder — export or copy
   everything there first, and give paths relative to it if a tool refuses an absolute one.
   `transfer` does not reach PdfCraft. Its main tools are in the tool list as `pdfcraft__<tool>` (`pdfcraft__doc_open`,
   …); every one of them is called with `app_tool {app: "pdfcraft", tool, arguments}` (`doc_combine`,
   `page_insert_file`, …; `app_tools` with a filter gives a tool's parameters). `app_execute` runs
   its commands by id (`app_commands` lists which have a headless tool).
2. **Plan the order** in `pdf.md`: part, pages, bookmark title. A cover first, the contents (if the
   parts have none), then the parts.
3. **Combine** (check each tool's parameters in its description first): `doc_combine {paths, out}`
   in that order, or `doc_open` the main file and `page_insert_file {doc, path, at}`;
   `page_move`, `page_rotate`, `page_delete` to fix the order. Images become pages through
   `doc_combine` too.
4. **Make it navigable:** `bookmark_add` (or `bookmark_from_structure` when the parts are tagged)
   one per part and section; `page_number` labels (i, ii… for the front matter);
   `doc_header_footer` for page numbers or a footer line when the parts have none; `links_from_urls`
   so web addresses click. `doc_set_info` with Title, Author, Subject, Keywords.
5. **Text in PdfCraft only if unavoidable:** new text (`page_add_text`, `doc_header_footer`) is
   only Helvetica, Times or Courier and only Western European letters — `ć`, `š`, `ž` and other
   letters are refused. Put real text in the source document and export again.
6. **Check:** `doc_info` (page count, sizes, fonts — every font embedded, security), and look at
   every page with `page_render {doc, page}` or `render_preview`: order, nothing cut, the same
   look as the source. For print: `pdfa_verify` when PDF/A is asked, page sizes and bleed as the
   printer wants them (`page_set_box`). `accessibility_check` when the PDF goes to the public.
7. **Save** with a path, never over another file: `doc_save {doc, path}` →
   `<project>_<what>_v1.pdf`. A smaller copy for email: `doc_reduce` or
   `doc_optimize {preset: "standard"}` → `_email.pdf`. A password (`doc_protect`) only when the
   user asked for one, and the password goes in the summary, not in the file name. Redaction
   (`redact_*`) and removing hidden content (`doc_remove_hidden`) are for good once saved: only on
   request, on a copy.

## Checklist

- [ ] Pages in the planned order; none missing, none twice, none rotated wrongly.
- [ ] Bookmarks for every part; page labels and numbers right.
- [ ] Title and author set; links click.
- [ ] Every font embedded; nothing substituted; the look matches the source exports.
- [ ] A size that fits its use (an email copy under ~10 MB).
- [ ] Saved as a new version; the sources untouched.

## At the end

The parts in order with their pages, the files (full and email copies) with their paths and
sizes, the checks done (fonts, PDF/A, accessibility) and anything that did not pass.
