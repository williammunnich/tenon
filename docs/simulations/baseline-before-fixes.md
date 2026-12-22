401 checks, 328 ok, 73 problems

### Meeting unlike-1: chrome-phone splits, firefox receives a shard, safari recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | made a 43-character secret from typed randomness | ok | 43 characters |
| chrome-phone | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| chrome-phone | hand-off code for shard 1 is shown and readable | ok | TENON1 S 95001269789 |
| chrome-phone | no script errors on the page | ok |  |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | received key shard from the other device's screen | ok | Done. Save or print the PDF, then close this page.  |
| firefox | the received key shard can be saved as a PDF | ok | 464204 bytes |
| firefox | no script errors on the page | ok |  |
| safari | the app loads | ok | version 0.1.0 |
| safari | main document and two key shards read from page pictures | ok | ["Main document: complete (backup rix5mnqa)","Checksum, compare with the page: hwd1yref8sg85fnnyg1q6anc8opk9tyykn7nb8f9hgmtyp7htdmrix5mnqa","Key shards unlocked: 0 of 2"] locked=2  |
| safari | two owners recover exactly the dealer's secret | ok | ready=true  |
| safari | the break-glass holder alone recovers the same secret | ok |  |
| safari | no script errors on the page | ok |  |

### Meeting unlike-2: safari splits, chrome-phone receives a shard, firefox recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| safari | the app loads | ok | version 0.1.0 |
| safari | made a 43-character secret from typed randomness | ok | 43 characters |
| safari | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| safari | hand-off code for shard 1 is shown and readable | ok | TENON1 S 91953621011 |
| safari | no script errors on the page | ok |  |
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | received key shard from the other device's screen | ok | Done. Save or print the PDF, then close this page.  |
| chrome-phone | the received key shard can be saved as a PDF | ok | 464128 bytes |
| chrome-phone | no script errors on the page | ok |  |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | main document and two key shards read from page pictures | ok | ["Main document: complete (backup ijnimxrh)","Checksum, compare with the page: hwd1yreni86xyod9c8eyqhayto5p3e6k9kd1whsyckkq7ragoxrijnimxrh","Key shards unlocked: 0 of 2"] locked=2  |
| firefox | two owners recover exactly the dealer's secret | ok | ready=true  |
| firefox | the break-glass holder alone recovers the same secret | ok |  |
| firefox | no script errors on the page | ok |  |

### Meeting unlike-3: firefox splits, safari receives a shard, chrome-laptop recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| firefox | the app loads | ok | version 0.1.0 |
| firefox | made a 43-character secret from typed randomness | ok | 43 characters |
| firefox | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| firefox | hand-off code for shard 1 is shown and readable | ok | TENON1 S 91953621011 |
| firefox | no script errors on the page | ok |  |
| safari | the app loads | ok | version 0.1.0 |
| safari | received key shard from the other device's screen | ok | Done. Save or print the PDF, then close this page.  |
| safari | the received key shard can be saved as a PDF | ok | 464024 bytes |
| safari | no script errors on the page | ok |  |
| chrome-laptop | the app loads | ok | version 0.1.0 |
| chrome-laptop | main document and two key shards read from page pictures | ok | ["Main document: complete (backup htzob3jo)","Checksum, compare with the page: hwd1yren1cfausnetu1z1ukeyep8p3uke4dfyrg7fr6m8y4ztn3htzob3jo","Key shards unlocked: 0 of 2"] locked=2  |
| chrome-laptop | two owners recover exactly the dealer's secret | ok | ready=true  |
| chrome-laptop | the break-glass holder alone recovers the same secret | ok |  |
| chrome-laptop | no script errors on the page | ok |  |

### Meeting like-chrome: chrome-phone splits, chrome-phone receives a shard, chrome-phone recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | made a 43-character secret from typed randomness | ok | 43 characters |
| chrome-phone | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| chrome-phone | hand-off code for shard 1 is shown and readable | ok | TENON1 S 91953621011 |
| chrome-phone | no script errors on the page | ok |  |
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | received key shard from the other device's screen | ok | Done. Save or print the PDF, then close this page.  |
| chrome-phone | the received key shard can be saved as a PDF | ok | 463822 bytes |
| chrome-phone | no script errors on the page | ok |  |
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | main document and two key shards read from page pictures | ok | ["Main document: complete (backup 8o36nu8r)","Checksum, compare with the page: hwd1yrenq53dcq11cy1mx36jjdcwzqudtiix5jzcu14rg7zex4k8o36nu8r","Key shards unlocked: 0 of 2"] locked=2  |
| chrome-phone | two owners recover exactly the dealer's secret | ok | ready=true  |
| chrome-phone | the break-glass holder alone recovers the same secret | ok |  |
| chrome-phone | no script errors on the page | ok |  |

### Meeting like-firefox: firefox splits, firefox receives a shard, firefox recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| firefox | the app loads | ok | version 0.1.0 |
| firefox | made a 43-character secret from typed randomness | ok | 43 characters |
| firefox | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| firefox | hand-off code for shard 1 is shown and readable | ok | TENON1 S 97631332076 |
| firefox | no script errors on the page | ok |  |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | received key shard from the other device's screen | ok | Done. Save or print the PDF, then close this page.  |
| firefox | the received key shard can be saved as a PDF | ok | 464341 bytes |
| firefox | no script errors on the page | ok |  |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | main document and two key shards read from page pictures | ok | ["Main document: complete (backup 8z8k8iyc)","Checksum, compare with the page: hwd1yreg31z78tzt9fcfn98mg9j3fwi58e747xm18eyjde1gkgg8z8k8iyc","Key shards unlocked: 0 of 2"] locked=2  |
| firefox | two owners recover exactly the dealer's secret | ok | ready=true  |
| firefox | the break-glass holder alone recovers the same secret | ok |  |
| firefox | no script errors on the page | ok |  |

### Meeting like-safari: safari splits, safari receives a shard, safari recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| safari | the app loads | ok | version 0.1.0 |
| safari | made a 43-character secret from typed randomness | ok | 43 characters |
| safari | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| safari | hand-off code for shard 1 is shown and readable | ok | TENON1 S 97631332076 |
| safari | no script errors on the page | ok |  |
| safari | the app loads | ok | version 0.1.0 |
| safari | received key shard from the other device's screen | ok | Done. Save or print the PDF, then close this page.  |
| safari | the received key shard can be saved as a PDF | ok | 464053 bytes |
| safari | no script errors on the page | ok |  |
| safari | the app loads | ok | version 0.1.0 |
| safari | main document and two key shards read from page pictures | ok | ["Main document: complete (backup 4oz6tm6y)","Checksum, compare with the page: hwd1yrerdgzsq6d84njx1tyckdcmr17pk4xp7szpibihbjuz35e4oz6tm6y","Key shards unlocked: 0 of 2"] locked=2  |
| safari | two owners recover exactly the dealer's secret | ok | ready=true  |
| safari | the break-glass holder alone recovers the same secret | ok |  |
| safari | no script errors on the page | ok |  |

### Mistakes, misunderstandings and accidents, on chrome-phone

| Device | Check | Result | What was seen |
|---|---|---|---|
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | split 1-of-1 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | split 2-of-2 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | split 1-of-3 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | split 3-of-5 with 2 break-glass works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | split 5-of-7 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | split 10-of-10 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | split 2-of-32 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | bad numbers refused with a sentence: needed more than made | ok | There must be at least as many shards as are needed to recover. |
| chrome-phone | bad numbers refused with a sentence: zero shards | ok | At least 1 shard must be needed to recover. |
| chrome-phone | bad numbers refused with a sentence: 33 shards | ok | At most 32 shards can be made at once. |
| chrome-phone | bad numbers refused with a sentence: empty numbers | ok | At least 1 shard must be needed to recover. |
| chrome-phone | bad numbers refused with a sentence: decimal numbers | **PROBLEM** | ACCEPTED, made 2 shards, needs 1 |
| chrome-phone | bad numbers refused with a sentence: negative | ok | There must be at least as many shards as are needed to recover. |
| chrome-phone | bad numbers refused with a sentence: 9 break-glass copies | ok | Make between 0 and 8 break-glass copies. |
| chrome-phone | bad numbers refused with a sentence: letters | ok | At least 1 shard must be needed to recover. |
| chrome-phone | empty secret refused with a sentence | ok | The secret is empty. |
| chrome-phone | oversized secret refused with a sentence | ok | The secret is 5000 bytes; the limit is 4096 bytes. |
| chrome-phone | secret with accents, emoji and trailing spaces splits and verifies | ok |  |
| chrome-phone | codewords accepted when typed as: exact words | ok |  |
| chrome-phone | codewords accepted when typed as: CAPITALS | ok |  |
| chrome-phone | codewords accepted when typed as: Capitalised Words | ok |  |
| chrome-phone | codewords accepted when typed as: one word per line | ok |  |
| chrome-phone | codewords accepted when typed as: extra spaces and tabs | ok |  |
| chrome-phone | codewords accepted when typed as: numbered list | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | codewords accepted when typed as: commas | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | codewords accepted when typed as: five per line as printed | ok |  |
| chrome-phone | codeword mistake refused: one misspelled word | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | ...and the message helps find it: one misspelled word | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | codeword mistake refused: two words swapped | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | ...and the message helps find it: two words swapped | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | codeword mistake refused: last word missing (23 words) | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | ...and the message helps find it: last word missing (23 words) | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | codeword mistake refused: one word twice (25 words) | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | ...and the message helps find it: one word twice (25 words) | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | codeword mistake refused: the codewords of another shard | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | ...and the message helps find it: the codewords of another shard | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | codeword mistake refused: nothing typed | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | ...and the message helps find it: nothing typed | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| chrome-phone | after a wrong try, the right codewords still work | ok |  |
| chrome-phone | pasted shard text, exact text: accepted | ok | Key shard stored. Type its codewords below. |
| chrome-phone | pasted shard text, with a space every 4 digits: accepted | ok | Key shard stored. Type its codewords below. |
| chrome-phone | pasted shard text, with line breaks: accepted | ok | Key shard stored. Type its codewords below. |
| chrome-phone | pasted shard text, with spaces around: accepted | ok | Key shard stored. Type its codewords below. |
| chrome-phone | pasted shard text, one digit changed: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| chrome-phone | pasted shard text, cut short: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| chrome-phone | pasted shard text, a web address: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| chrome-phone | pasted shard text, the whole hand-off code: accepted | **PROBLEM** | This is not a code from a tenon or paperback document. |
| chrome-phone | a key shard of a different backup is refused with a sentence that says so | **PROBLEM** |  / This key shard is for backup p9cpbg8r, but the main document is backup crbu8wac. |
| chrome-phone | with 1 of 2 shards the app says how many more are needed | ok | ["Main document: complete (backup crbu8wac)","Checksum, compare with the page: hwd1yreguep85i71ucny96hfoat9a7zrbm8zk4skknq1ekxiyiycrbu8wac","Key shards unlocked: 1 of 2 (hwnwdhpa)"] |
| chrome-phone | the same shard scanned twice is recognised | ok | Already scanned. |
| chrome-phone | two shards but no main document: the app says the main document is missing | ok | ["Main document: not scanned yet","Key shards unlocked: 2 of 2 (hwnwdhpa, h5j8ambe)"] |
| chrome-phone | main document with one code not scanned: the app says which part is missing | ok | main codes: 4; status: ["Main document: 1 code(s) still to scan","Key shards unlocked: 0 of ?"] |
| chrome-phone | Receive, shown a printed key shard code instead of a hand-off code: says what to do | ok | This is not a tenon hand-off code. |
| chrome-phone | Receive, shown a randomness contribution: says so | **PROBLEM** | This hand-off code is of a kind this version does not know. |
| chrome-phone | Receive, shown an unrelated QR code: says so | ok | This is not a tenon hand-off code. |
| chrome-phone | Recover, shown a hand-off code: accepted or explained | ok | This is not a code from a tenon or paperback document. |
| chrome-phone | Recover, shown a randomness contribution: explained | ok | This is not a code from a tenon or paperback document. |
| chrome-phone | Recover, shown the page's version code: explained (not treated as a failure of the page) | **PROBLEM** | This is not a code from a tenon or paperback document. |
| chrome-phone | a photo with no readable code says so | ok | No QR code found in that photo. Move closer and try again. |
| chrome-phone | Make-a-secret, shown a key shard hand-off code: refused with a sentence | ok | That code is not a contribution from another phone. |
| chrome-phone | camera problem (permission refused) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotAllowedError). Use a photo instead. |
| chrome-phone | camera problem (no camera present) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotFoundError). Use a photo instead. |
| chrome-phone | camera problem (camera busy in another app) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotReadableError). Use a photo instead. |
| chrome-phone | browser without camera access is explained | ok | Live camera is not available here. Use a photo instead. |
| chrome-phone | camera noise without a camera gives a sentence, and the other sources still work | ok | The camera is not available here. |
| chrome-phone | a secret can still be made without any camera | ok | 43 characters |
| chrome-phone | full recovery by typing only, no camera | ok |  |
| chrome-phone | tapping Split a second time does not silently replace shards already handed out | **PROBLEM** | REPLACED fsf3wj3y with 55tqjete without warning |
| chrome-phone | after a split the secret box cannot be changed by accident (or the screen says the documents hold the old secret) | **PROBLEM** | the box is still editable; the documents below silently keep the old secret |
| chrome-phone | closing or reloading the page with unsaved documents asks first | **PROBLEM** | NO warning: a reload loses every document |
| chrome-phone | one accidental tap on 'Finish and forget everything' does not wipe unsaved documents | **PROBLEM** | everything was wiped by a single tap, nothing had been saved |
| chrome-phone | the list shows which documents have been saved or handed off | **PROBLEM** | no mark: with 5 shards it is easy to lose track of who has theirs |
| chrome-phone | 'Make secret' does not silently overwrite a secret already typed | **PROBLEM** | the typed secret was replaced without asking |
| chrome-phone | reloading in the middle of a recovery asks first | **PROBLEM** | NO warning: scanned pages and typed codewords are lost |
| chrome-phone | looking at another tab and coming back keeps the recovery | ok | ["Main document: complete (backup 5815x53w)","Checksum, compare with the page: hwd1yre8hm9t5izwcaidyatrggmm5b9fedqw75t3p98qdp6p15n5815x53w","Key shards unlocked: 1 of 2 (h3sme4hy)"] |
| chrome-phone | one accidental tap on 'Forget everything' in Recover does not wipe the progress | **PROBLEM** | wiped by a single tap |
| chrome-phone | with nothing in memory, leaving the page is not blocked | ok |  |
| chrome-phone | no script errors on the page | ok |  |

### Poor pictures of a key shard code, on chrome-phone

| Device | Check | Result | What was seen |
|---|---|---|---|
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | dense key shard code, clean: read | ok | read |
| chrome-phone | dense key shard code, small (300 px): read | ok | read |
| chrome-phone | dense key shard code, tiny (180 px): not readable, and the app says so | **PROBLEM** | read |
| chrome-phone | dense key shard code, slightly blurred: read | ok | read |
| chrome-phone | dense key shard code, blurred: read | ok | read |
| chrome-phone | dense key shard code, tilted 7 degrees: read | ok | read |
| chrome-phone | dense key shard code, tilted 30 degrees: read | ok | read |
| chrome-phone | dense key shard code, sideways: read | ok | read |
| chrome-phone | dense key shard code, upside down: read | ok | read |
| chrome-phone | dense key shard code, low contrast: read | ok | read |
| chrome-phone | dense key shard code, grainy: read | ok | read |
| chrome-phone | dense key shard code, strong JPEG compression: read | ok | read |
| chrome-phone | dense key shard code, edge cut off: not readable, and the app says so | ok | NOT read. App said: No QR code found in that photo. Move closer and try again. |
| chrome-phone | no script errors on the page | ok |  |

### Accidental reload, on chrome-phone

| Device | Check | Result | What was seen |
|---|---|---|---|
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | after an accidental reload nothing secret is left on the page (by design) | ok | secret box: empty; documents: gone |
| chrome-phone | after a reload nothing was written to the device's storage | ok | localStorage 0, sessionStorage 0, cookies '' |
| chrome-phone | no script errors on the page | ok |  |

### Mistakes, misunderstandings and accidents, on firefox

| Device | Check | Result | What was seen |
|---|---|---|---|
| firefox | the app loads | ok | version 0.1.0 |
| firefox | split 1-of-1 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | split 2-of-2 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | split 1-of-3 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | split 3-of-5 with 2 break-glass works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | split 5-of-7 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | split 10-of-10 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | split 2-of-32 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | bad numbers refused with a sentence: needed more than made | ok | There must be at least as many shards as are needed to recover. |
| firefox | bad numbers refused with a sentence: zero shards | ok | At least 1 shard must be needed to recover. |
| firefox | bad numbers refused with a sentence: 33 shards | ok | At most 32 shards can be made at once. |
| firefox | bad numbers refused with a sentence: empty numbers | ok | At least 1 shard must be needed to recover. |
| firefox | bad numbers refused with a sentence: decimal numbers | **PROBLEM** | ACCEPTED, made 2 shards, needs 1 |
| firefox | bad numbers refused with a sentence: negative | ok | There must be at least as many shards as are needed to recover. |
| firefox | bad numbers refused with a sentence: 9 break-glass copies | ok | Make between 0 and 8 break-glass copies. |
| firefox | bad numbers refused with a sentence: letters | ok | At least 1 shard must be needed to recover. |
| firefox | empty secret refused with a sentence | ok | The secret is empty. |
| firefox | oversized secret refused with a sentence | ok | The secret is 5000 bytes; the limit is 4096 bytes. |
| firefox | secret with accents, emoji and trailing spaces splits and verifies | ok |  |
| firefox | codewords accepted when typed as: exact words | ok |  |
| firefox | codewords accepted when typed as: CAPITALS | ok |  |
| firefox | codewords accepted when typed as: Capitalised Words | ok |  |
| firefox | codewords accepted when typed as: one word per line | ok |  |
| firefox | codewords accepted when typed as: extra spaces and tabs | ok |  |
| firefox | codewords accepted when typed as: numbered list | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | codewords accepted when typed as: commas | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | codewords accepted when typed as: five per line as printed | ok |  |
| firefox | codeword mistake refused: one misspelled word | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | ...and the message helps find it: one misspelled word | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | codeword mistake refused: two words swapped | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | ...and the message helps find it: two words swapped | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | codeword mistake refused: last word missing (23 words) | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | ...and the message helps find it: last word missing (23 words) | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | codeword mistake refused: one word twice (25 words) | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | ...and the message helps find it: one word twice (25 words) | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | codeword mistake refused: the codewords of another shard | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | ...and the message helps find it: the codewords of another shard | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | codeword mistake refused: nothing typed | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | ...and the message helps find it: nothing typed | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| firefox | after a wrong try, the right codewords still work | ok |  |
| firefox | pasted shard text, exact text: accepted | ok | Key shard stored. Type its codewords below. |
| firefox | pasted shard text, with a space every 4 digits: accepted | ok | Key shard stored. Type its codewords below. |
| firefox | pasted shard text, with line breaks: accepted | ok | Key shard stored. Type its codewords below. |
| firefox | pasted shard text, with spaces around: accepted | ok | Key shard stored. Type its codewords below. |
| firefox | pasted shard text, one digit changed: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| firefox | pasted shard text, cut short: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| firefox | pasted shard text, a web address: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| firefox | pasted shard text, the whole hand-off code: accepted | **PROBLEM** | This is not a code from a tenon or paperback document. |
| firefox | a key shard of a different backup is refused with a sentence that says so | **PROBLEM** |  / This key shard is for backup 1htmzm1c, but the main document is backup y4sem8wo. |
| firefox | with 1 of 2 shards the app says how many more are needed | ok | ["Main document: complete (backup y4sem8wo)","Checksum, compare with the page: hwd1yredcxm5szxnheyeh93wmmtgouy3q4qwtkiyxk9cbnennd7y4sem8wo","Key shards unlocked: 1 of 2 (hjnycpia)"] |
| firefox | the same shard scanned twice is recognised | ok | Already scanned. |
| firefox | two shards but no main document: the app says the main document is missing | ok | ["Main document: not scanned yet","Key shards unlocked: 2 of 2 (hjnycpia, ht98wzny)"] |
| firefox | main document with one code not scanned: the app says which part is missing | ok | main codes: 4; status: ["Main document: 1 code(s) still to scan","Key shards unlocked: 0 of ?"] |
| firefox | Receive, shown a printed key shard code instead of a hand-off code: says what to do | ok | This is not a tenon hand-off code. |
| firefox | Receive, shown a randomness contribution: says so | **PROBLEM** | This hand-off code is of a kind this version does not know. |
| firefox | Receive, shown an unrelated QR code: says so | ok | This is not a tenon hand-off code. |
| firefox | Recover, shown a hand-off code: accepted or explained | ok | This is not a code from a tenon or paperback document. |
| firefox | Recover, shown a randomness contribution: explained | ok | This is not a code from a tenon or paperback document. |
| firefox | Recover, shown the page's version code: explained (not treated as a failure of the page) | **PROBLEM** | This is not a code from a tenon or paperback document. |
| firefox | a photo with no readable code says so | ok | No QR code found in that photo. Move closer and try again. |
| firefox | Make-a-secret, shown a key shard hand-off code: refused with a sentence | ok | That code is not a contribution from another phone. |
| firefox | camera problem (permission refused) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotAllowedError). Use a photo instead. |
| firefox | camera problem (no camera present) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotFoundError). Use a photo instead. |
| firefox | camera problem (camera busy in another app) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotReadableError). Use a photo instead. |
| firefox | browser without camera access is explained | ok | Live camera is not available here. Use a photo instead. |
| firefox | camera noise without a camera gives a sentence, and the other sources still work | ok | The camera is not available here. |
| firefox | a secret can still be made without any camera | ok | 43 characters |
| firefox | full recovery by typing only, no camera | ok |  |
| firefox | tapping Split a second time does not silently replace shards already handed out | **PROBLEM** | REPLACED nxtrkyar with ik3kis8r without warning |
| firefox | after a split the secret box cannot be changed by accident (or the screen says the documents hold the old secret) | **PROBLEM** | the box is still editable; the documents below silently keep the old secret |
| firefox | closing or reloading the page with unsaved documents asks first | **PROBLEM** | NO warning: a reload loses every document |
| firefox | one accidental tap on 'Finish and forget everything' does not wipe unsaved documents | **PROBLEM** | everything was wiped by a single tap, nothing had been saved |
| firefox | the list shows which documents have been saved or handed off | **PROBLEM** | no mark: with 5 shards it is easy to lose track of who has theirs |
| firefox | 'Make secret' does not silently overwrite a secret already typed | **PROBLEM** | the typed secret was replaced without asking |
| firefox | reloading in the middle of a recovery asks first | **PROBLEM** | NO warning: scanned pages and typed codewords are lost |
| firefox | looking at another tab and coming back keeps the recovery | ok | ["Main document: complete (backup fg5xcsoo)","Checksum, compare with the page: hwd1yrefdrgsmqc9h3kt37k7kerxzzixnsfnmb7u3pr8jtayqkyfg5xcsoo","Key shards unlocked: 1 of 2 (h57qpzdy)"] |
| firefox | one accidental tap on 'Forget everything' in Recover does not wipe the progress | **PROBLEM** | wiped by a single tap |
| firefox | with nothing in memory, leaving the page is not blocked | ok |  |
| firefox | no script errors on the page | ok |  |

### Poor pictures of a key shard code, on firefox

| Device | Check | Result | What was seen |
|---|---|---|---|
| firefox | the app loads | ok | version 0.1.0 |
| firefox | dense key shard code, clean: read | ok | read |
| firefox | dense key shard code, small (300 px): read | ok | read |
| firefox | dense key shard code, tiny (180 px): not readable, and the app says so | ok | NOT read. App said: No QR code found in that photo. Move closer and try again. |
| firefox | dense key shard code, slightly blurred: read | ok | read |
| firefox | dense key shard code, blurred: read | **PROBLEM** | NOT read. App said: No QR code found in that photo. Move closer and try again. |
| firefox | dense key shard code, tilted 7 degrees: read | ok | read |
| firefox | dense key shard code, tilted 30 degrees: read | ok | read |
| firefox | dense key shard code, sideways: read | ok | read |
| firefox | dense key shard code, upside down: read | ok | read |
| firefox | dense key shard code, low contrast: read | ok | read |
| firefox | dense key shard code, grainy: read | ok | read |
| firefox | dense key shard code, strong JPEG compression: read | ok | read |
| firefox | dense key shard code, edge cut off: not readable, and the app says so | **PROBLEM** | read |
| firefox | no script errors on the page | ok |  |

### Accidental reload, on firefox

| Device | Check | Result | What was seen |
|---|---|---|---|
| firefox | the app loads | ok | version 0.1.0 |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | after an accidental reload nothing secret is left on the page (by design) | ok | secret box: empty; documents: gone |
| firefox | after a reload nothing was written to the device's storage | ok | localStorage 0, sessionStorage 0, cookies '' |
| firefox | no script errors on the page | ok |  |

### Mistakes, misunderstandings and accidents, on safari

| Device | Check | Result | What was seen |
|---|---|---|---|
| safari | the app loads | ok | version 0.1.0 |
| safari | split 1-of-1 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | split 2-of-2 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | split 1-of-3 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | split 3-of-5 with 2 break-glass works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | split 5-of-7 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | split 10-of-10 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | split 2-of-32 works and verifies | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | bad numbers refused with a sentence: needed more than made | ok | There must be at least as many shards as are needed to recover. |
| safari | bad numbers refused with a sentence: zero shards | ok | At least 1 shard must be needed to recover. |
| safari | bad numbers refused with a sentence: 33 shards | ok | At most 32 shards can be made at once. |
| safari | bad numbers refused with a sentence: empty numbers | ok | At least 1 shard must be needed to recover. |
| safari | bad numbers refused with a sentence: decimal numbers | **PROBLEM** | ACCEPTED, made 2 shards, needs 1 |
| safari | bad numbers refused with a sentence: negative | ok | There must be at least as many shards as are needed to recover. |
| safari | bad numbers refused with a sentence: 9 break-glass copies | ok | Make between 0 and 8 break-glass copies. |
| safari | bad numbers refused with a sentence: letters | ok | At least 1 shard must be needed to recover. |
| safari | empty secret refused with a sentence | ok | The secret is empty. |
| safari | oversized secret refused with a sentence | ok | The secret is 5000 bytes; the limit is 4096 bytes. |
| safari | secret with accents, emoji and trailing spaces splits and verifies | ok |  |
| safari | codewords accepted when typed as: exact words | ok |  |
| safari | codewords accepted when typed as: CAPITALS | ok |  |
| safari | codewords accepted when typed as: Capitalised Words | ok |  |
| safari | codewords accepted when typed as: one word per line | ok |  |
| safari | codewords accepted when typed as: extra spaces and tabs | ok |  |
| safari | codewords accepted when typed as: numbered list | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | codewords accepted when typed as: commas | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | codewords accepted when typed as: five per line as printed | ok |  |
| safari | codeword mistake refused: one misspelled word | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | ...and the message helps find it: one misspelled word | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | codeword mistake refused: two words swapped | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | ...and the message helps find it: two words swapped | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | codeword mistake refused: last word missing (23 words) | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | ...and the message helps find it: last word missing (23 words) | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | codeword mistake refused: one word twice (25 words) | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | ...and the message helps find it: one word twice (25 words) | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | codeword mistake refused: the codewords of another shard | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | ...and the message helps find it: the codewords of another shard | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | codeword mistake refused: nothing typed | ok | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | ...and the message helps find it: nothing typed | **PROBLEM** | Those codewords do not open this key shard. Check the spelling and the order. |
| safari | after a wrong try, the right codewords still work | ok |  |
| safari | pasted shard text, exact text: accepted | ok | Key shard stored. Type its codewords below. |
| safari | pasted shard text, with a space every 4 digits: accepted | ok | Key shard stored. Type its codewords below. |
| safari | pasted shard text, with line breaks: accepted | ok | Key shard stored. Type its codewords below. |
| safari | pasted shard text, with spaces around: accepted | ok | Key shard stored. Type its codewords below. |
| safari | pasted shard text, one digit changed: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| safari | pasted shard text, cut short: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| safari | pasted shard text, a web address: refused with a sentence | ok | This is not a code from a tenon or paperback document. |
| safari | pasted shard text, the whole hand-off code: accepted | **PROBLEM** | This is not a code from a tenon or paperback document. |
| safari | a key shard of a different backup is refused with a sentence that says so | **PROBLEM** |  / This key shard is for backup 95k3i4ay, but the main document is backup a6y7heec. |
| safari | with 1 of 2 shards the app says how many more are needed | ok | ["Main document: complete (backup a6y7heec)","Checksum, compare with the page: hwd1yrefhsgdwgx79ih9bcekomxwf55y6s9334kecf4ws9j5ytua6y7heec","Key shards unlocked: 1 of 2 (hixqszte)"] |
| safari | the same shard scanned twice is recognised | ok | Already scanned. |
| safari | two shards but no main document: the app says the main document is missing | ok | ["Main document: not scanned yet","Key shards unlocked: 2 of 2 (hixqszte, hpymx4qa)"] |
| safari | main document with one code not scanned: the app says which part is missing | ok | main codes: 4; status: ["Main document: 1 code(s) still to scan","Key shards unlocked: 0 of ?"] |
| safari | Receive, shown a printed key shard code instead of a hand-off code: says what to do | ok | This is not a tenon hand-off code. |
| safari | Receive, shown a randomness contribution: says so | **PROBLEM** | This hand-off code is of a kind this version does not know. |
| safari | Receive, shown an unrelated QR code: says so | ok | This is not a tenon hand-off code. |
| safari | Recover, shown a hand-off code: accepted or explained | ok | This is not a code from a tenon or paperback document. |
| safari | Recover, shown a randomness contribution: explained | ok | This is not a code from a tenon or paperback document. |
| safari | Recover, shown the page's version code: explained (not treated as a failure of the page) | **PROBLEM** | This is not a code from a tenon or paperback document. |
| safari | a photo with no readable code says so | ok | No QR code found in that photo. Move closer and try again. |
| safari | Make-a-secret, shown a key shard hand-off code: refused with a sentence | ok | That code is not a contribution from another phone. |
| safari | camera problem (permission refused) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotAllowedError). Use a photo instead. |
| safari | camera problem (no camera present) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotFoundError). Use a photo instead. |
| safari | camera problem (camera busy in another app) is explained in plain words with what to do next | **PROBLEM** | The camera could not be opened (NotReadableError). Use a photo instead. |
| safari | browser without camera access is explained | ok | Live camera is not available here. Use a photo instead. |
| safari | camera noise without a camera gives a sentence, and the other sources still work | ok | The camera is not available here. |
| safari | a secret can still be made without any camera | ok | 43 characters |
| safari | full recovery by typing only, no camera | ok |  |
| safari | tapping Split a second time does not silently replace shards already handed out | **PROBLEM** | REPLACED h17n9xgc with ctsuuc7y without warning |
| safari | after a split the secret box cannot be changed by accident (or the screen says the documents hold the old secret) | **PROBLEM** | the box is still editable; the documents below silently keep the old secret |
| safari | closing or reloading the page with unsaved documents asks first | **PROBLEM** | NO warning: a reload loses every document |
| safari | one accidental tap on 'Finish and forget everything' does not wipe unsaved documents | **PROBLEM** | everything was wiped by a single tap, nothing had been saved |
| safari | the list shows which documents have been saved or handed off | **PROBLEM** | no mark: with 5 shards it is easy to lose track of who has theirs |
| safari | 'Make secret' does not silently overwrite a secret already typed | **PROBLEM** | the typed secret was replaced without asking |
| safari | reloading in the middle of a recovery asks first | **PROBLEM** | NO warning: scanned pages and typed codewords are lost |
| safari | looking at another tab and coming back keeps the recovery | ok | ["Main document: complete (backup gx8rdfph)","Checksum, compare with the page: hwd1yrey85kwtk5sa5n4xqmq7bea9a8z3e1neto1tycof1sohkegx8rdfph","Key shards unlocked: 1 of 2 (hshbrxra)"] |
| safari | one accidental tap on 'Forget everything' in Recover does not wipe the progress | **PROBLEM** | wiped by a single tap |
| safari | with nothing in memory, leaving the page is not blocked | ok |  |
| safari | no script errors on the page | ok |  |

### Poor pictures of a key shard code, on safari

| Device | Check | Result | What was seen |
|---|---|---|---|
| safari | the app loads | ok | version 0.1.0 |
| safari | dense key shard code, clean: read | ok | read |
| safari | dense key shard code, small (300 px): read | ok | read |
| safari | dense key shard code, tiny (180 px): not readable, and the app says so | **PROBLEM** | read |
| safari | dense key shard code, slightly blurred: read | ok | read |
| safari | dense key shard code, blurred: read | ok | read |
| safari | dense key shard code, tilted 7 degrees: read | ok | read |
| safari | dense key shard code, tilted 30 degrees: read | ok | read |
| safari | dense key shard code, sideways: read | ok | read |
| safari | dense key shard code, upside down: read | ok | read |
| safari | dense key shard code, low contrast: read | ok | read |
| safari | dense key shard code, grainy: read | ok | read |
| safari | dense key shard code, strong JPEG compression: read | ok | read |
| safari | dense key shard code, edge cut off: not readable, and the app says so | ok | NOT read. App said: No QR code found in that photo. Move closer and try again. |
| safari | no script errors on the page | ok |  |

### Accidental reload, on safari

| Device | Check | Result | What was seen |
|---|---|---|---|
| safari | the app loads | ok | version 0.1.0 |
| safari | the app loads | ok | version 0.1.0 |
| safari | after an accidental reload nothing secret is left on the page (by design) | ok | secret box: empty; documents: gone |
| safari | after a reload nothing was written to the device's storage | ok | localStorage 0, sessionStorage 0, cookies '' |
| safari | no script errors on the page | ok |  |

### Live camera (pretend cameras)

| Device | Check | Result | What was seen |
|---|---|---|---|
| chrome-phone, pretend camera filming the main page | the app loads | ok | version 0.1.0 |
| chrome-phone, pretend camera filming the main page | the live camera opens and shows a picture | ok | 1280x720 |
| chrome-phone, pretend camera filming the main page | the live camera reads the main document from a filmed page | ok | ["Main document: complete (backup xf1cfmjr)","Checksum, compare with the page: hwd1yrey684kmh5w8u34ksup3a8tcefs3dc9j6x711tnd571kknxf1cfmjr","Key shards unlocked: 0 of 2"] |
| chrome-phone, pretend camera filming the main page | camera noise is added to the randomness pool | ok | added |
| chrome-phone, pretend camera filming the main page | no script errors on the page | ok |  |
| chrome-phone, pretend camera filming the shard page | the app loads | ok | version 0.1.0 |
| chrome-phone, pretend camera filming the shard page | the live camera opens and shows a picture | ok | 1280x720 |
| chrome-phone, pretend camera filming the shard page | the live camera reads the dense key shard code from a filmed page | ok | {"status":["Main document: not scanned yet","Key shards unlocked: 0 of ?"],"locked":1,"ready":false,"error":"","message":"Key shard stored. Type its codewords below."} |
| chrome-phone, pretend camera filming the shard page | camera noise is added to the randomness pool | ok | added |
| chrome-phone, pretend camera filming the shard page | no script errors on the page | ok |  |
| firefox, pretend camera showing a test pattern | the app loads | ok | version 0.1.0 |
| firefox, pretend camera showing a test pattern | the live camera opens and shows a picture | ok | 1920x1080 |
| firefox, pretend camera showing a test pattern | camera noise is added to the randomness pool | ok | added |
| firefox, pretend camera showing a test pattern | no script errors on the page | ok |  |
