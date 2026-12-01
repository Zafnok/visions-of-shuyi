---
id: "0779"
title: Record the Chinese reader's changes to the names and glossary
type: content
milestone: M6 Story & dialogue
model: haiku-4.5 / gpt-6-luna
effort: low
status: done
blocked_by: ["0725"]
nick_input: none
completed: 2026-11-30
---

# 0779 — Record the Chinese reader's changes to the names and glossary

## Context

0725 made the Chinese lists in the private repository
(`assets-private/story/zh/`: `names.md`, `glossary.md`, `styles.md`)
and the plain review page `for-review.md` for Nick's wife, the native
reader 0045 named (`docs/design/voices-languages-and-script.md`,
*Chinese (Simplified)*). 0726 doesn't start until that page records her
changes and the date she read it (0726, *Nick input*).

She read it, and Nick passed on her changes on 2026-11-30: new forms
for some people, short forms, places, factions, gods and magic terms,
and one stat (Crit); every other row she read and kept. The
`zh/README.md` (*7. The native reader*) says how a change of hers is
made: recorded in `for-review.md` (*Changes*), made in `names.md` or
`glossary.md`, and in every pack entry that used the old form, in one
change. There is no pack yet (0726 makes it), so the lists are all.

## Nick input

None: the changes are hers, passed on by Nick.

## Scope

**In:**
- `assets-private/story/zh/names.md`, `glossary.md`: her forms, with
  the old form in each row's note.
- `styles.md`: its example lines that name a renamed character.
- `for-review.md`: the rows, the *Changes* table and the *Read by her*
  line.

**Out (do not do):**
- The pack itself (0726).
- Terms built on an old form that she didn't name (the Houndmaster's
  Axe, Vigil Light): asked of Nick in the PR, changed by 0726 if she
  wants them changed.
- The English names.

## Implementation steps

1. On a private branch, change each row she named in `names.md` and
   `glossary.md`, and every other place in `zh/` that writes the old
   form.
2. Fill `for-review.md`'s *Changes* table and date its *Read by her*
   line.
3. Check that the font's Chinese set has every new character
   (`assets-src/fonts/fusion-pixel-12px-monospaced-zh_hans.bdf`).
4. Private pull request, and its pin file here (`cargo xtask assets-pin
   --add`), by the `content-change` skill.

## Acceptance criteria

- [x] `for-review.md` lists each of her changes under *Changes* and its
      *Read by her* line has a date.
- [x] No old form is left in `zh/` outside the *Changes* table and the
      rows' "was" notes, but for the two derived item names under *Out*.
- [x] Every new character is in the font's Chinese set.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- None: documents only. The gates check the pin file.

## Completion notes

Done 2026-11-30 in private branch `t0779-chinese-reader-changes`.

- 23 rows changed or kept (*Changes* in `for-review.md`); the Pyre's
  second candidate was dropped, since she kept every row she didn't
  name. CRITICAL! takes Crit's new word too, being the same term.
- `names.md`'s character-meaning table swaps the two characters the new
  forms dropped for the two they brought.
- All new characters are in the font's Chinese set; no atlas change is
  needed until 0726 makes the pack.
- Asked of Nick: whether the Houndmaster's Axe and Vigil Light, whose
  Chinese names were built on the Hounds' and the Vigil's old forms,
  should follow the new ones.
