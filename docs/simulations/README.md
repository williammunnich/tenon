# Simulations: where tenon went wrong in use, and what was changed

updated: 2026-12-21
run with: `./build.sh simulate`
code: `tools/simulate/` (`run.py`, `server.py`, `driver.js`)
full tables: [baseline-before-fixes.md](baseline-before-fixes.md), [after-fixes.md](after-fixes.md)

## What was simulated

A simulation opens the real built app in a real browser, and a script operates the page the way a person would: it types into the boxes, taps the buttons and feeds pictures to the scanners. Nothing in the app is replaced by a stand-in.

| What | How it was simulated |
|---|---|
| Unlike devices | Google Chrome with a phone-sized window and an Android phone's name (engine: Blink, as on Android), Firefox (engine: Gecko), Safari (engine: WebKit, the engine of every iPhone browser) |
| A meeting | Three browsers as three devices. One makes a secret and splits it 2-of-3 with one break-glass copy. One receives key shard 1 from a picture of the first one's screen. One recovers from pictures of the printed pages (rendered at 200 dots per inch) and the codewords read off the pages, then recovers again from the break-glass copy alone. |
| Like and unlike | Six meetings: three with a different browser in each role, three with the same browser in all roles |
| Number of people | 1-of-1, 2-of-2, 1-of-3, 3-of-5 with two break-glass copies, 5-of-7, 10-of-10, 2-of-32 |
| Bad numbers | Needed more than made, zero, 33, empty, decimals, negative, letters, 9 break-glass copies, empty secret, oversized secret, a secret with accents, emoji and trailing spaces |
| Bad manual entry | Codewords in capitals, one per line, numbered, with commas; one misspelled; two swapped; one missing; one extra; another shard's; none. Code text with spaces, line breaks, a changed digit, cut short, a web address, a whole hand-off code |
| Loss of data | One shard missing, no main document, one code of a long main document missing, a shard from another backup |
| Wrong code in the wrong place | Printed codes shown to Receive, hand-off and version codes shown to Recover, a key shard shown to "Make a secret", an unrelated QR code, a photo with no code |
| No camera | Permission refused, no camera, camera in use, a browser without camera access; then a whole recovery by typing only |
| Poor photos | Small, tiny, blurred, tilted, sideways, upside down, low contrast, grainy, heavily compressed, edge cut off, a third cut off, taken at an angle, glare, half in shadow, several of these together |
| Misclicks | Split tapped twice, the secret edited after a split, one tap on each red "forget" button, "Make secret" over a typed secret, switching tabs mid-recovery |
| Accidental reload | A real reload in the middle of a split; then a look at what is left on the page and in the browser's storage |
| Live camera | Chrome's pretend camera playing a film of a printed main document and of a printed key shard; Firefox's pretend camera for the "camera noise" source |

## What it cannot show

- These are desktop browsers. No real phone, touch screen, phone keyboard or real camera took part. Safari on a Mac is the same engine as Safari on an iPhone, but not the same program.
- The pretend camera shows a perfectly still, flat, evenly lit page. A hand-held phone does not.
- The "Share" button opens the phone's own share sheet, which a script cannot operate.
- Whether a person understands a sentence cannot be measured by a script. The checks only test that a sentence is there, names the right thing and says what to do next.
- Real airplane mode was not tried.

## Result

| Run | Checks | Passed | Problems |
|---|---|---|---|
| Before the fixes (source commit `4b8ff79`) | 401 | 328 | 73 |
| After the fixes (30 more checks were added along the way) | 431 | 430 | 1 |

The 73 problems were 24 different ones, nearly all found three times (once in each browser).

The one problem left in the final full run was a mistake in the test, not in the app: the test misspells a codeword by changing its last letter, and in Safari's run the result happened to be another real codeword, so the app (correctly) answered "real codewords, but together they do not add up" instead of naming a misspelled word. The test now uses a letter no codeword ends with, and that scenario was run again in all three browsers: 249 of 249 checks passed.

One more thing happened once and is not explained for certain: in the first run after the fixes, one Safari-only meeting did not reach "ready" after the codewords were entered. It passed in the three repeats and in the final full run. The likely cause is the test's reading of codewords from the page text (it dropped a row when two words were set two spaces apart); that reading was made tolerant. The test now records what each unlock attempt answered, so a repeat would show the cause.

**What did not go wrong, before or after:** every meeting recovered exactly the secret that was split, in all six mixes of browsers. Every group size split and verified. Wrong codewords, altered code text and pages of another backup were never accepted. After a reload nothing secret was left on the page or in the browser's storage. The live camera read both printed pages. No simulation produced a wrong secret; the failures were all of the kind "a person could lose the backup or be left without a useful message".

## Problems found, and the remedies

"Tested" means the same simulation was run again on the changed app and passed in Chrome, Firefox and Safari.

| # | What went wrong | What a person would suffer | Remedy | Tested |
|---|---|---|---|---|
| 1 | Tapping "Split the secret" a second time silently made a new backup with new shards | Shards already handed out stop matching the main document handed out later. Nobody notices until recovery fails. | While documents are in memory, Split is refused with a sentence, and the form is locked. | Yes |
| 2 | The secret box could still be edited after a split | The screen shows one secret, the documents hold another | The secret and the numbers are read-only until "Finish and forget everything" | Yes |
| 3 | Reloading or closing the page gave no warning | Every unsaved document is gone; shards saved so far are useless without the rest | The browser asks first while unsaved documents, received documents or a recovery are in memory. Nothing is stored, by design. | Yes |
| 4 | One tap on "Finish and forget everything" wiped everything | Same as 3 | Two taps; the first says how many documents were never saved or handed off | Yes |
| 5 | One tap on "Forget everything" in Recover wiped all scanned pages | Scanning and typing 24 words per shard again | Two taps | Yes |
| 6 | Nothing showed which documents had been saved or handed off | With five holders, someone leaves without theirs | A tick with "saved", "shared" or "shown as QR" on each line | Yes |
| 7 | "Make secret" replaced a secret that had been typed in | A password typed with care is gone | Asks for a second tap when the box holds typed text | Yes |
| 8 | Decimal numbers were cut down without a word (2.5 and 1.5 became 2 and 1) | A split with different numbers than typed | Numbers are checked first; each bad case gets its own sentence | Yes |
| 9 | Codewords typed as a numbered list or with commas were refused | A careful person is told their correct words are wrong | Capitals, line breaks, commas and numbering are accepted | Yes |
| 10 | Every codeword mistake gave the same sentence ("do not open this key shard. Check the spelling and the order.") | 24 words to re-read with no hint where the mistake is | A misspelled word is named with its position and close real words. A missing or extra word is counted. A wrong order is recognised by the words' built-in check. Another shard's words are recognised as such. An empty box says what to type. | Yes |
| 11 | A hand-off code pasted or scanned in Recover was "not a code from a tenon or paperback document" | A holder who only has the hand-off code is stuck | Recover accepts hand-off codes and unlocks the shard with the codewords they carry | Yes |
| 12 | A shard from another backup was refused with two backup names and nothing else | No hint what to do | The sentence says pages must show the same backup name, and mentions break-glass sets. A shard scanned by mistake can be removed. Two shards of different backups are now refused even before a main document is scanned. | Yes |
| 13 | Receive, shown a randomness contribution, said "of a kind this version does not know" | Sounds like a broken app | Says what it is and where it belongs | Yes |
| 14 | Receive, shown a printed page, said only "not a tenon hand-off code" | The holder does not know the page belongs in Recover | Says so | Yes |
| 15 | Recover, shown the page's small version code, called it not a tenon code. A photo of a whole page contains that code. | An error on screen although the page was read correctly | The version code is recognised and explained; in a photo with several codes the message about the main code is the one that stays | Yes |
| 16 | Camera failures showed the browser's internal name ("NotAllowedError") | Means nothing to most people | Plain words for blocked, missing and busy cameras, and how to go on without one | Yes |
| 17 | A file that is not a picture, given to "Use a photo", failed silently | Nothing happens | A sentence | By reading the code only |
| 18 | Codewords typed halfway vanished when another page was scanned (found by reading the code) | Typing again | Typed text is kept | Yes |
| 19 | The live camera never reported the same code twice, even after "Forget everything" (found by reading the code) | A page cannot be scanned again without restarting the camera | The same code counts again after three seconds out of view | By reading the code only |
| 20 | "Use a photo" always opened the camera on phones (found by reading the code) | An existing picture or scan could not be picked | The phone now offers camera, photo library and files | Not testable on a desktop browser |
| 21 | A break-glass document handed off by QR code lost its "BREAK-GLASS COPY" notice and file name on the receiving device (found by reading the code) | A break-glass page that looks like a normal shard | Hand-off codes for break-glass documents are marked, and the receiving device prints the notice | Yes (automated test) |
| 22 | Nothing said what the two numbers mean | "Needed: 1" with three shards gives each holder the whole secret; "needed = made" loses the secret with one lost page | A plain sentence under the numbers, with a warning for both cases | Shown on screen; wording not measurable |
| 23 | Nothing said what to do next during recovery | People stop with one shard and no main document | A "Next:" line in the progress list | Shown on screen; wording not measurable |
| 24 | Saving all key shards on the device that split (to print them) leaves enough files there to open the secret (found by thinking through real use) | The split protects nothing until those files, the trash and any cloud backup are cleaned | A warning appears as soon as enough key shards were saved or shared from one device | Yes |

Also changed: a secret that starts or ends with a space or a line break is pointed out at split and at recovery (it is kept exactly); "Copy" confirms and warns that the clipboard may sync; an empty paste box gets a sentence; text that was refused stays in the paste box so a slip can be corrected.

## Poor photos of a dense key shard code

Read in all three browsers: clean, small (300 pixels), slightly blurred, tilted 7 and 30 degrees, sideways, upside down, low contrast, grainy, strong JPEG compression, taken at a slight angle, a glare spot, half in shadow, and grainy, tilted and compressed together.

Three of these were not read in one browser each on the first try after the fixes (small and half in shadow in Firefox, slight angle in Safari). Remedy, tested: when the usual sizes find nothing, the photo reader now tries more sizes, each also without smoothing, and then a pass that evens out the lighting.

Read in some browsers only (the others say that no code could be read and how to retake the photo): tiny (180 pixels), heavily blurred, an edge cut off.

Not read in any browser: a third of the code cut off, taken at a steep angle. The message asks for a photo that is "sharp, flat, evenly lit and whole".

A damaged picture was never read as a different code. That is by construction: QR codes carry their own error correction, and every tenon document is signed.

## Flaws in practice that no simulation shows

Found by thinking through how the tool is used. These are properties of the method, written down in the README under "What it does not protect against":

- The device that splits sees the secret, and the person splitting sees it too.
- The 24 codewords are printed on the same page as the code they unlock. They add protection only if someone cuts them off and keeps them apart.
- A hand-off code on a screen is a whole key shard, codewords included. A camera in the room that sees it has that shard.
- A secret typed on a phone passes through the phone's keyboard app. A copied secret can be read by other apps and may sync to other devices.
- Printers and print services may keep a copy of a page.
- The "it worked" check tests the documents in memory, not the paper. Scan each printed page once to check it.
- Any group that reaches the needed number can recover without the others knowing. The paper keeps no record.
- A break-glass copy of the same secret is that secret in an envelope: its two pages together open it.
- Pages carry short random names, not people's names. Write on the paper whose it is.
- A 43-character generated secret may be longer than some systems allow as a password.

No flaw was found in the cryptography itself, which is paperback's and unchanged. That is not a claim that it has none: this project has had no review by a person and no security audit (see the notice at the top of the main README).

## How to run it again

```
./build.sh simulate                      # everything, about 20 minutes
./build.sh simulate --only meeting       # only the three-device meetings
./build.sh simulate --only failures-firefox
./build.sh simulate --out report.md      # also write the full table
```

Safari opens in the background in your normal Safari and its test tabs are closed afterwards. Chrome and Firefox run without windows and with throwaway profiles.

To add a scenario: write a function in `tools/simulate/driver.js` that operates the page and calls `rec(name, ok, note)` for each thing checked, then add it to `SIMS` at the bottom of that file.
