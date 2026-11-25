# Citations (1.7)

Open **Create → Citations**. Choose a local `.bib` or `.bibtex` file, pick **IEEE ·
numbered** or **APA 7 · author–year**, and Apply. IEEE is the default. The entry
search matches keys, titles and authors; the first 50 matches are shown. Select
an entry to preview the formatted reference. **Insert citation** appends its
command to the selected text object, or creates a text object if none is selected.
Finish active inline editing before opening settings.

Write citations in ordinary text, including lists or emphasis:

```text
A useful result \cite{smith2024}.
Related work \cite{smith2024,council2020}.
```

Citations are resolved in prose outside inline/display mathematics and code.
They stay as editable source commands; formatting never replaces authored source.
Private notes and non-text objects do not generate references. Keys are case
sensitive. Unknown keys have visible `?key` markers and are listed in Citations;
correct the command or choose/relink the matching bibliography before HTML/PDF
export or presenting.

## Linking and copies

Leave **Keep a project copy** off to link the selected original. Changes to that
file refresh citations and references automatically using the existing file
watch/reconciliation mechanism. Refresh waits for active editing/operations to
settle, preserving caret/geometry and document history. Source changes never
write back to the original. Invalid, missing or unreadable sources retain the
last validated display, mark Citations with a red source error, and require repair or
**Choose / relink BibTeX** before export. The project saves validated metadata so
editing remains possible after restart even while a source is unavailable.

Enable **Keep a project copy** to detach from the original. Unsaved presentations
are saved first; cancelling Save discards the pending settings. Apply copies the
validated bytes into `assets/owned`, retaining the original unchanged. Save the
presentation after applying changes. To replace a copy with an external link,
choose the external file again and turn the copy option off.

Copies participate in document Undo/Redo, Save As and portable ZIPs. A ZIP carries
the complete bibliography file and editable metadata, including uncited records,
as well as presenter notes. HTML/PDF contain only cited reference records and
resolved citation labels; source paths, uncited records and private notes are
excluded. Export freezes current validated source data and fonts.

## Formats and generated references

IEEE uses bracketed numbers in first-use order across slides. Repeated keys reuse
the same number; reordering slides can change first-use numbering. APA uses
author–year labels and alphabetically ordered references; same-author/year works
receive letter suffixes. Style changes apply to the whole presentation and are
undoable. The preview shows the supplied metadata in the chosen format.

The built-in formatters cover the common author/title/year, journal, volume,
issue, pages, publisher, edition, conference, thesis, DOI and URL fields. Article
and book layouts follow [APA's reference guide](https://apastyle.apa.org/instructional-aids/reference-guide.pdf)
and [IEEE's reference guide](https://journals.ieeeauthorcenter.ieee.org/wp-content/uploads/sites/7/IEEE_Reference_Guide.pdf).
Titles retain supplied capitalisation. Unfamiliar entry types use a generic
reference; check unusual publication types, incomplete names/dates and required
institutional exceptions in the preview. These are two built-in formatters;
CSL/BST style-file import and a complete BibLaTeX rules engine are outside 1.7.

**Generate References slide** creates one derived slide at the end, containing
only references cited in text objects. Its ID and any subsequent manual slide
position are retained when settings change. New/removed citations, style changes
and linked source updates regenerate its content. It uses the current theme and
template and fits the list down to a 10px minimum font. An oversized list shows
an editor warning and stops HTML/PDF/presentation output; turn the generated
slide off or shorten the cited list. This version generates one references page.

The generated list itself is derived. Other objects/notes can be added to that
slide; turning references off preserves an annotated slide as ordinary content.
An empty generated slide is removed. Undo restores it. Deleting that slide clears
the generation setting; it can be generated again through Citations. Duplicate
is explained as unavailable for a generated references slide.

## Input and error handling

Input stays local/offline. UTF-8 files are limited to 2 MiB and 4,096 entries;
expanded fields have a 4 MiB total budget. Quoted/braced values, protected names,
string abbreviations/concatenation, standard month names and bounded `crossref`
inheritance are supported. Duplicate keys/fields, unknown string abbreviations,
cycles, malformed input and oversized expansions produce useful errors. Common
TeX text formatting/accents are converted as text; other commands stay literal.
BibTeX/TeX commands are never executed and URLs do not load remote resources.
A rejected file displays its error in red in Citations; choosing a valid replacement
or removing the bibliography clears that error styling.

## Checks and user testing

Offline checks use existing inputs:

```bash
bash dev/cargo.sh test --locked
bash dev/cargo.sh build --locked
node dev/tests/citations.test.cjs
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 \
  LECTERN_VERIFY_APPEARANCE=light LECTERN_VERIFY_1_7=1 ./target/debug/lectern
```

Repeat the native command with `dark`; expect `1.7 CHECK PASSED` and exit zero.
It creates projects/libraries under `.cache`, modifies only generated BibTeX
fixtures, and runs app-only callbacks/captures with no physical input. A focused
history rerun adds `LECTERN_VERIFY_1_7_HISTORY_ONLY=1`. Keep failures/logs, rebuild
with the same offline command after a fix, and rerun the affected check. No
installation, download or sandbox change is a recovery step.

User testing covers actual file pickers/portal persistence and real BibTeX files:
link, edit/replace/move a source, relink, copy, save/reopen/Save As/ZIP on another
folder; insert/edit both single and compound commands; change styles; generate,
reorder, remove and Undo references; inspect PDF/HTML and long-list warnings.
For local design history, check buttons and Ctrl+Z/Ctrl+Shift+Z/Ctrl+Y after typing,
color/font changes, component inclusion, numeric edits, drags and nudges. Confirm
Cancel and preview preferences retain their existing behavior. Testing acceptance
precedes any future installation or publication.

Insertion preserves a completed code/display-math fence by putting the command
on the next line. Close an unfinished block before using Insert citation, or
select another text object; an error preserves the document rather than adding
an inactive command inside that block.
