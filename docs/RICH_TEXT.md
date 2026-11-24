# 1.2 rich text development checkpoint

Create → Add Object → **Rich text** combines prose, mathematics and code.
The user accepted these 1.2 controls; the current source version is 1.4.0 development.
See [canvas controls](CANVAS.md). This remains active development;
compatibility with presentations made by previous versions is not required.
Keep original projects when trying development builds. No Flatpak installation
or release publication is part of this checkpoint.

## Source and appearance

Use `**bold**`, `*italic*`, backtick-delimited inline code and `$x^2$` inline math.
For display mathematics, put `$$` on separate lines:

```text
$$
x &= 1
y &= 2
$$
```

Multiple lines become an aligned KaTeX equation. Existing authored `\begin{…}`
environments are passed through. KaTeX supports a bounded subset of LaTeX;
errors stay editable. Deck macros work in inline and display equations. Use
unique macro names, since KaTeX already defines commands such as `\R`.

Triple backticks on separate lines delimit multiline code. An optional language
label is accepted, but code is literal, without syntax highlighting or execution.
Whitespace/newlines are retained. Unclosed fences remain literal so they can be
corrected. Display math cannot be nested inside a code block.

Use `- Parent` and indent `- Child` by two spaces for each nested level (up to
eight). Tasks use `- [ ]` or `- [x]`; edit the marker to change their state.

The inspector's **Background** adds a theme surface/border to the whole object.
**Fonts** groups Text font and Monospace font under **Use default fonts**.
When on, text uses its presentation/theme defaults and code uses the presentation
Monospace font in Defaults. Turn it off to choose each object font independently.
KaTeX retains its bundled mathematics fonts. Font and color role inheritance
otherwise follows existing text styles. Export embeds the resolved code family;
an unavailable or unembeddable font produces an actionable error.

## Editing controls

Double-click rich text or an equation within it. The active span/block shows
source; inactive mathematics remains typeset. The native controls above the
inspector provide Bold, Italic, Code, Math (inline/display), alignment, Finish
and Cancel. There are no floating controls below the object. Code wraps a
multiline selection in fences. Math wraps the selection or inserts delimiters
at the caret. The source-field controls work when editing through the inspector.

- Ctrl+B / Ctrl+I: bold / italic.
- Ctrl+M / Ctrl+Shift+M: inline / display math.
- Tab / Shift+Tab: indent / outdent lines; code uses literal tabs.
- Ctrl+Enter or Ctrl+Tab: finish and leave on-slide editing.
- Escape: cancel the entire session, including its alignment changes.
- Ctrl+Z / Ctrl+Shift+Z while editing: local undo / redo.

Finish groups the session into one document undo step. Source, style and geometry
remain Rust-owned validated state. No rendered HTML is persisted. Code stays
escaped in the editor, thumbnails, clipboard and exports.

## Verification and recovery

From the repository root, using the existing offline rootless image:

```sh
bash dev/cargo.sh test --locked
node dev/tests/inline-editor.test.cjs
node dev/tests/math.test.cjs
node dev/tests/interactive.test.cjs
bash dev/cargo.sh build --locked
GDK_BACKEND=x11 G_DEBUG=fatal-criticals LECTERN_VERIFY_RENDER=1 LECTERN_VERIFY_1_2=1 ./target/debug/lectern
```

Expected: all Rust tests, 15 rich-text/media JavaScript tests, a warning-free build and
`1.2 RICH TEXT CHECK PASSED` naming a disposable `.cache/v12-rich-*` directory.
The native check covers mixed math/code/nested tasks, independent code font,
Save's raised surface, native Math/Cancel/Finish/alignment controls, Tab, exact
session history, save/reopen, fresh-process validation and frozen HTML/PDF.
It captures only its exact app window. Do not rebuild the executable during
native checks: fresh-process validation must use the same binary. On failure,
retain logs and disposable output, inspect the stated error, and rebuild/retry
after a correction; no dependency download, installation or sandbox expansion.

Manual acceptance in the development app:

1. Check Save's visible surface in light and dark appearance. Primary Save,
   dropdown Save As and keyboard shortcuts should retain their behavior.
2. Mix prose, repeated inline equations, multiline equations and code; edit with
   the physical pointer/keyboard, including selections, Unicode and arrow entry.
3. Try Math/Code actions, nested bullets, Tab/Shift+Tab and Ctrl+Tab exit. Confirm
   the fixed toolbar remains reachable, with readable focus and no keyboard trap.
4. Change alignment, Background and Code font. Cancel a session, then finish one
   and undo/redo. Save/reopen a new test project and compare HTML/PDF, including
   thumbnails and multiline layout. Correct invalid math before exporting.

Automated events are not a substitute for physical input and user acceptance.
Consult NOTES.md for the current installed/released version and observed checks. Drag ghosting
from R02 remains unreproduced; [ordered appearances](APPEARANCES.md) are in 1.4; portability remains deferred.
