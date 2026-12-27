## Context

All defects were reproduced in a browser with sample data or by a failing test before they were fixed. Sources: the review of `dev` at `0e48428`.

## Decisions

### 1. A double click is judged by the control it started on
The Apps view, with its list and "Add app", remembers which button the last click was on. A click with `detail > 1` on another button is dropped in the capture phase, before any row sees it. This covers Done, Save, Cancel, Remove and the arrows with one handler. A quick second click on the same switch still works. A delay after closing was rejected: it would also swallow clicks the user means.

### 2. Unsaved text belongs to the row, not to the form
The draft moves from `AppRuleEditor` to `AppRuleCard`, so closing the form does not end it. Rows that a search leaves out are hidden instead of removed. Asking "Discard changes?" was rejected: it interrupts, and keeping the text costs nothing. Cancel stays the way to discard.

### 3. Fonts from npm instead of a wider security rule
Allowing Google's servers in the content security policy would be one line, but adds a network request that tells a third party when the app is opened. An integrity test keeps remote styles and fonts out. Vite would inline a font under 4 kB as a `data:` address, which the policy blocks too; the smallest one used is 5.8 kB.

### 4. A change that cannot be saved changes nothing
Settings follow what the rules already do: save first, then apply. Applying "off" even without saving was considered for the Share switch. It would turn sharing on again at the next start without a word, so the window says instead that sharing is still on.

### 5. The preview says what a file name can tell
The program may not be running while its text is edited, so its folder and arguments are unknown. `is_game_by_name` answers yes, maybe or no; "maybe" keeps the preview and adds a sentence. The real detection is not touched.

## Risks

- The fonts change how the installed app looks: it now matches the design. Text is a little wider than in the system font.
