431 checks, 430 ok, 1 problems

### Meeting unlike-1: chrome-phone splits, firefox receives a shard, safari recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | made a 43-character secret from typed randomness | ok | 43 characters |
| chrome-phone | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| chrome-phone | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| chrome-phone | hand-off code for shard 1 is shown and readable | ok | TENON1 S 91953621011 |
| chrome-phone | no script errors on the page | ok |  |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | received key shard from the other device's screen | ok | Received. It is only in this page's memory: tap Save PDF or Share now. You also need the main document, if you do not have it yet.  |
| firefox | the received key shard can be saved as a PDF | ok | 463664 bytes |
| firefox | no script errors on the page | ok |  |
| safari | the app loads | ok | version 0.1.0 |
| safari | main document and two key shards read from page pictures | ok | ["Main document: complete (backup dwiqj7zy)","Checksum, compare with the page: hwd1yrerhnk3njt3ttyqp5sfugxknoakebcutgerz88mi6o6n31dwiqj7zy","Key shards unlocked: 0 of 2","Next: type the 24 codewords for the key shard below and tap Unlock."] locked=2  |
| safari | two owners recover exactly the dealer's secret | ok | ready=true  tries: unlocked / 24 words: These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). / unlocked |
| safari | the break-glass holder alone recovers the same secret | ok |  |
| safari | no script errors on the page | ok |  |

### Meeting unlike-2: safari splits, chrome-phone receives a shard, firefox recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| safari | the app loads | ok | version 0.1.0 |
| safari | made a 43-character secret from typed randomness | ok | 43 characters |
| safari | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| safari | hand-off code for shard 1 is shown and readable | ok | TENON1 S 95001269789 |
| safari | no script errors on the page | ok |  |
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | received key shard from the other device's screen | ok | Received. It is only in this page's memory: tap Save PDF or Share now. You also need the main document, if you do not have it yet.  |
| chrome-phone | the received key shard can be saved as a PDF | ok | 464043 bytes |
| chrome-phone | no script errors on the page | ok |  |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | main document and two key shards read from page pictures | ok | ["Main document: complete (backup j8t4kzgh)","Checksum, compare with the page: hwd1yrefg8i9jbbygusd7r59zpzpedftkaaxztapuh7yiz8tuk3j8t4kzgh","Key shards unlocked: 0 of 2","Next: type the 24 codewords for the key shard below and tap Unlock."] locked=2  |
| firefox | two owners recover exactly the dealer's secret | ok | ready=true  tries: unlocked / 24 words: These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). / unlocked |
| firefox | the break-glass holder alone recovers the same secret | ok |  |
| firefox | no script errors on the page | ok |  |

### Meeting unlike-3: firefox splits, safari receives a shard, chrome-laptop recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| firefox | the app loads | ok | version 0.1.0 |
| firefox | made a 43-character secret from typed randomness | ok | 43 characters |
| firefox | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| firefox | hand-off code for shard 1 is shown and readable | ok | TENON1 S 97631332076 |
| firefox | no script errors on the page | ok |  |
| safari | the app loads | ok | version 0.1.0 |
| safari | received key shard from the other device's screen | ok | Received. It is only in this page's memory: tap Save PDF or Share now. You also need the main document, if you do not have it yet.  |
| safari | the received key shard can be saved as a PDF | ok | 464015 bytes |
| safari | no script errors on the page | ok |  |
| chrome-laptop | the app loads | ok | version 0.1.0 |
| chrome-laptop | main document and two key shards read from page pictures | ok | ["Main document: complete (backup mo9jznwr)","Checksum, compare with the page: hwd1yredaqrh18jsyax5fijw5xmjr7grskpurt8rw6ej8ynw6fsmo9jznwr","Key shards unlocked: 0 of 2","Next: type the 24 codewords for the key shard below and tap Unlock."] locked=2  |
| chrome-laptop | two owners recover exactly the dealer's secret | ok | ready=true  tries: unlocked / 24 words: These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). / unlocked |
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
| chrome-phone | received key shard from the other device's screen | ok | Received. It is only in this page's memory: tap Save PDF or Share now. You also need the main document, if you do not have it yet.  |
| chrome-phone | the received key shard can be saved as a PDF | ok | 463980 bytes |
| chrome-phone | no script errors on the page | ok |  |
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | main document and two key shards read from page pictures | ok | ["Main document: complete (backup nccnah1c)","Checksum, compare with the page: hwd1yrernq8y17zxbodtitodo5rnyy465aoyrxm4dmnctrarz6hnccnah1c","Key shards unlocked: 0 of 2","Next: type the 24 codewords for the key shard below and tap Unlock."] locked=2  |
| chrome-phone | two owners recover exactly the dealer's secret | ok | ready=true  tries: unlocked / 24 words: These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). / unlocked |
| chrome-phone | the break-glass holder alone recovers the same secret | ok |  |
| chrome-phone | no script errors on the page | ok |  |

### Meeting like-firefox: firefox splits, firefox receives a shard, firefox recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| firefox | the app loads | ok | version 0.1.0 |
| firefox | made a 43-character secret from typed randomness | ok | 43 characters |
| firefox | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| firefox | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| firefox | hand-off code for shard 1 is shown and readable | ok | TENON1 S 95001269789 |
| firefox | no script errors on the page | ok |  |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | received key shard from the other device's screen | ok | Received. It is only in this page's memory: tap Save PDF or Share now. You also need the main document, if you do not have it yet.  |
| firefox | the received key shard can be saved as a PDF | ok | 464213 bytes |
| firefox | no script errors on the page | ok |  |
| firefox | the app loads | ok | version 0.1.0 |
| firefox | main document and two key shards read from page pictures | ok | ["Main document: complete (backup gn7rfejr)","Checksum, compare with the page: hwd1yrebxd68zadxh6w78ety8hswn9u3mrxk7oxtdigfryb9j1rgn7rfejr","Key shards unlocked: 0 of 2","Next: type the 24 codewords for the key shard below and tap Unlock."] locked=2  |
| firefox | two owners recover exactly the dealer's secret | ok | ready=true  tries: unlocked / 24 words: These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). / unlocked |
| firefox | the break-glass holder alone recovers the same secret | ok |  |
| firefox | no script errors on the page | ok |  |

### Meeting like-safari: safari splits, safari receives a shard, safari recovers

| Device | Check | Result | What was seen |
|---|---|---|---|
| safari | the app loads | ok | version 0.1.0 |
| safari | made a 43-character secret from typed randomness | ok | 43 characters |
| safari | split finished and shows the green verification | ok | ✓ It worked. Every document was read back and the secret recovered from them. |
| safari | six PDFs are offered (main, 3 shards, break-glass main and shard) | ok | 6 Save buttons |
| safari | hand-off code for shard 1 is shown and readable | ok | TENON1 S 94548628375 |
| safari | no script errors on the page | ok |  |
| safari | the app loads | ok | version 0.1.0 |
| safari | received key shard from the other device's screen | ok | Received. It is only in this page's memory: tap Save PDF or Share now. You also need the main document, if you do not have it yet.  |
| safari | the received key shard can be saved as a PDF | ok | 461341 bytes |
| safari | no script errors on the page | ok |  |
| safari | the app loads | ok | version 0.1.0 |
| safari | main document and two key shards read from page pictures | ok | ["Main document: complete (backup uudnxm5c)","Checksum, compare with the page: hwd1yregjftkxim1ke497hr4pqwee9w1fkhwegp6x7dr7f3oaq5uudnxm5c","Key shards unlocked: 0 of 2","Next: type the 24 codewords for the key shard below and tap Unlock."] locked=2  |
| safari | two owners recover exactly the dealer's secret | ok | ready=true  tries: unlocked / 24 words: These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). / unlocked |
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
| chrome-phone | bad numbers refused with a sentence: needed more than made | ok | "Needed to recover" (5) cannot be more than "Shards to make" (3): nobody could ever recover the secret. |
| chrome-phone | bad numbers refused with a sentence: zero shards | ok | "Shards to make" must be a whole number from 1 to 32. |
| chrome-phone | bad numbers refused with a sentence: 33 shards | ok | "Shards to make" must be a whole number from 1 to 32. |
| chrome-phone | bad numbers refused with a sentence: empty numbers | ok | "Shards to make" must be a whole number from 1 to 32. |
| chrome-phone | bad numbers refused with a sentence: decimal numbers | ok | "Shards to make" must be a whole number from 1 to 32. |
| chrome-phone | bad numbers refused with a sentence: negative | ok | "Needed to recover" must be a whole number, at least 1. |
| chrome-phone | bad numbers refused with a sentence: 9 break-glass copies | ok | Break-glass copies must be a whole number from 0 to 8. |
| chrome-phone | bad numbers refused with a sentence: letters | ok | "Shards to make" must be a whole number from 1 to 32. |
| chrome-phone | empty secret refused with a sentence | ok | Type the secret to protect in the box at the top first, or make a new random one. |
| chrome-phone | oversized secret refused with a sentence | ok | The secret is 5000 bytes; the limit is 4096 bytes. |
| chrome-phone | secret with accents, emoji and trailing spaces splits and verifies | ok |  |
| chrome-phone | codewords accepted when typed as: exact words | ok |  |
| chrome-phone | codewords accepted when typed as: CAPITALS | ok |  |
| chrome-phone | codewords accepted when typed as: Capitalised Words | ok |  |
| chrome-phone | codewords accepted when typed as: one word per line | ok |  |
| chrome-phone | codewords accepted when typed as: extra spaces and tabs | ok |  |
| chrome-phone | codewords accepted when typed as: numbered list | ok |  |
| chrome-phone | codewords accepted when typed as: commas | ok |  |
| chrome-phone | codewords accepted when typed as: five per line as printed | ok |  |
| chrome-phone | codeword mistake refused: one misspelled word | ok | Check the spelling: word 8 ("pausx") is not a codeword; did you mean pause?. |
| chrome-phone | ...and the message helps find it: one misspelled word | ok | Check the spelling: word 8 ("pausx") is not a codeword; did you mean pause?. |
| chrome-phone | codeword mistake refused: two words swapped | ok | All 24 are real codewords, but together they do not add up. Usually two words are in the wrong order, or one was swapped for a different real word. Read them again from the page: left to right, top row first. |
| chrome-phone | ...and the message helps find it: two words swapped | ok | All 24 are real codewords, but together they do not add up. Usually two words are in the wrong order, or one was swapped for a different real word. Read them again from the page: left to right, top row first. |
| chrome-phone | codeword mistake refused: last word missing (23 words) | ok | There are 23 words here, but a key shard has exactly 24. A word is missing: count them against the page, row by row. |
| chrome-phone | ...and the message helps find it: last word missing (23 words) | ok | There are 23 words here, but a key shard has exactly 24. A word is missing: count them against the page, row by row. |
| chrome-phone | codeword mistake refused: one word twice (25 words) | ok | There are 25 words here, but a key shard has exactly 24. There is a word too many: one may be typed twice. |
| chrome-phone | ...and the message helps find it: one word twice (25 words) | ok | There are 25 words here, but a key shard has exactly 24. There is a word too many: one may be typed twice. |
| chrome-phone | codeword mistake refused: the codewords of another shard | ok | These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). |
| chrome-phone | ...and the message helps find it: the codewords of another shard | ok | These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). |
| chrome-phone | codeword mistake refused: nothing typed | ok | Type the 24 codewords printed at the bottom of this key shard's page. |
| chrome-phone | ...and the message helps find it: nothing typed | ok | Type the 24 codewords printed at the bottom of this key shard's page. |
| chrome-phone | after a wrong try, the right codewords still work | ok |  |
| chrome-phone | pasted shard text, exact text: accepted | ok | Key shard stored. Type its codewords below. |
| chrome-phone | pasted shard text, with a space every 4 digits: accepted | ok | Key shard stored. Type its codewords below. |
| chrome-phone | pasted shard text, with line breaks: accepted | ok | Key shard stored. Type its codewords below. |
| chrome-phone | pasted shard text, with spaces around: accepted | ok | Key shard stored. Type its codewords below. |
| chrome-phone | pasted shard text, one digit changed: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| chrome-phone | pasted shard text, cut short: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| chrome-phone | pasted shard text, a web address: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| chrome-phone | pasted shard text, the whole hand-off code: accepted | ok | Key shard h5ppnowy added and unlocked (the hand-off code carried its codewords). |
| chrome-phone | a key shard of a different backup is refused with a sentence that says so | ok |  / This key shard is for a different backup (dpdjyk8r) than the main document (asexp8qa). Pages only work together if they show the same backup name. A break-glass key shard only works with its own break-glass main document. |
| chrome-phone | with 1 of 2 shards the app says how many more are needed | ok | ["Main document: complete (backup asexp8qa)","Checksum, compare with the page: hwd1yre8onymwb6zdbxkmfkgnqyoup3bnqjekw4ripucqeyjhyzasexp8qa","Key shards unlocked: 1 of 2 (h5ppnowy)","Next: scan 1 more key shard of backup asexp8qa."] |
| chrome-phone | the same shard scanned twice is recognised | ok | That code was already scanned. Nothing was added twice. |
| chrome-phone | two shards but no main document: the app says the main document is missing | ok | ["Main document: not scanned yet","Key shards unlocked: 2 of 2 (h5ppnowy, h7ogct6o)","Next: scan the main document. Key shards alone recover nothing."] |
| chrome-phone | main document with one code not scanned: the app says which part is missing | ok | main codes: 4; status: ["Main document: 1 code(s) still to scan","Key shards unlocked: 0 of ?","Next: scan the other code(s) of the main document."] |
| chrome-phone | Receive, shown a printed key shard code instead of a hand-off code: says what to do | ok | That is a code from a printed page. Receive is only for hand-off codes shown on the screen of the device that is splitting. To rebuild a secret from printed pages, use the Recover tab. |
| chrome-phone | Receive, shown a randomness contribution: says so | ok | That is a randomness contribution from another phone. It is used in Split, under "Make a new random secret together", not here. |
| chrome-phone | Receive, shown an unrelated QR code: says so | ok | This is not a tenon hand-off code. Ask the person who is splitting to tap "Hand off by QR" next to your document and scan that screen. |
| chrome-phone | Recover, shown a hand-off code: accepted or explained | ok | ["Main document: not scanned yet","Key shards unlocked: 1 of 2 (hhpqcyyy)","Next: scan the main document. Key shards alone recover nothing."] |
| chrome-phone | Recover, shown a randomness contribution: explained | ok | That is a randomness contribution from another phone. It is used in Split, under "Make a new random secret together", not for recovery. |
| chrome-phone | Recover, shown the page's version code: explained (not treated as a failure of the page) | ok | That is the page's version code: it only says which tenon version made the page (the Check tab reads it). For recovery, scan the larger codes on the first page. |
| chrome-phone | a photo with no readable code says so | ok | No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| chrome-phone | Make-a-secret, shown a key shard hand-off code: refused with a sentence | ok | That code is not a contribution from another phone. |
| chrome-phone | camera problem (permission refused) is explained in plain words with what to do next | ok | The camera is blocked for this page. Allow it in the browser's settings for this site, then tap "Start camera" again. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| chrome-phone | camera problem (no camera present) is explained in plain words with what to do next | ok | This device has no camera that the browser can use. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| chrome-phone | camera problem (camera busy in another app) is explained in plain words with what to do next | ok | The camera is in use by another app. Close that app, then tap "Start camera" again. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| chrome-phone | browser without camera access is explained | ok | This browser does not give web pages a live camera. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| chrome-phone | camera noise without a camera gives a sentence, and the other sources still work | ok | The camera is not available here. |
| chrome-phone | a secret can still be made without any camera | ok | 43 characters |
| chrome-phone | full recovery by typing only, no camera | ok |  |
| chrome-phone | tapping Split a second time does not silently replace shards already handed out | ok | kept 4abgfxxh.  |
| chrome-phone | after a split the secret box cannot be changed by accident (or the screen says the documents hold the old secret) | ok | locked |
| chrome-phone | closing or reloading the page with unsaved documents asks first | ok | the browser will ask before leaving |
| chrome-phone | one accidental tap on 'Finish and forget everything' does not wipe unsaved documents | ok | asks for a second tap: Tap again to forget. 4 documents were never saved or handed off |
| chrome-phone | the second tap does forget everything | ok |  |
| chrome-phone | the list shows which documents have been saved or handed off | ok | marked after saving |
| chrome-phone | 'Make secret' does not silently overwrite a secret already typed | ok | kept; The secret box already holds text that was typed in. Tap "Make secret" again to replace it with a new random secret. |
| chrome-phone | reloading in the middle of a recovery asks first | ok | asks |
| chrome-phone | looking at another tab and coming back keeps the recovery | ok | ["Main document: complete (backup 85gwyb3h)","Checksum, compare with the page: hwd1yreyyof6jkj35gcf8dkro5t1an6tifjbmszqbrdo8rf9a4p85gwyb3h","Key shards unlocked: 1 of 2 (h7nspd9a)","Next: scan 1 more key shard of backup 85gwyb3h."] |
| chrome-phone | one accidental tap on 'Forget everything' in Recover does not wipe the progress | ok | asks for a second tap |
| chrome-phone | codewords typed halfway are kept when another page is scanned | ok | ["half typed words",""] |
| chrome-phone | a key shard scanned by mistake can be taken out again | ok | locked now: 1 |
| chrome-phone | saving 2 of 2-needed key shards on one device brings a warning | ok | 2 key shards were saved or shared from this one device, and 2 are enough to open the secret. Until those files are deleted (also from Downloads, the trash and any cloud backup), this device alone defeats the split. Safer: let each holder scan their key shard with "Hand off by QR", or print each page straight away and delete the file. |
| chrome-phone | with nothing in memory, leaving the page is not blocked | ok |  |
| chrome-phone | no script errors on the page | ok |  |

### Poor pictures of a key shard code, on chrome-phone

| Device | Check | Result | What was seen |
|---|---|---|---|
| chrome-phone | the app loads | ok | version 0.1.0 |
| chrome-phone | dense key shard code, clean: read | ok | read |
| chrome-phone | dense key shard code, small (300 px): read | ok | read |
| chrome-phone | dense key shard code, tiny (180 px): read, or the app says clearly that it could not | ok | read |
| chrome-phone | dense key shard code, slightly blurred: read | ok | read |
| chrome-phone | dense key shard code, blurred: read, or the app says clearly that it could not | ok | read |
| chrome-phone | dense key shard code, tilted 7 degrees: read | ok | read |
| chrome-phone | dense key shard code, tilted 30 degrees: read | ok | read |
| chrome-phone | dense key shard code, sideways: read | ok | read |
| chrome-phone | dense key shard code, upside down: read | ok | read |
| chrome-phone | dense key shard code, low contrast: read | ok | read |
| chrome-phone | dense key shard code, grainy: read | ok | read |
| chrome-phone | dense key shard code, strong JPEG compression: read | ok | read |
| chrome-phone | dense key shard code, edge cut off: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| chrome-phone | dense key shard code, a third cut off: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| chrome-phone | dense key shard code, taken at a slight angle: read | ok | read |
| chrome-phone | dense key shard code, taken at a steep angle: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| chrome-phone | dense key shard code, glare spot: read, or the app says clearly that it could not | ok | read |
| chrome-phone | dense key shard code, half in shadow: read | ok | read |
| chrome-phone | dense key shard code, grainy, tilted and compressed together: read, or the app says clearly that it could not | ok | read |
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
| firefox | bad numbers refused with a sentence: needed more than made | ok | "Needed to recover" (5) cannot be more than "Shards to make" (3): nobody could ever recover the secret. |
| firefox | bad numbers refused with a sentence: zero shards | ok | "Shards to make" must be a whole number from 1 to 32. |
| firefox | bad numbers refused with a sentence: 33 shards | ok | "Shards to make" must be a whole number from 1 to 32. |
| firefox | bad numbers refused with a sentence: empty numbers | ok | "Shards to make" must be a whole number from 1 to 32. |
| firefox | bad numbers refused with a sentence: decimal numbers | ok | "Shards to make" must be a whole number from 1 to 32. |
| firefox | bad numbers refused with a sentence: negative | ok | "Needed to recover" must be a whole number, at least 1. |
| firefox | bad numbers refused with a sentence: 9 break-glass copies | ok | Break-glass copies must be a whole number from 0 to 8. |
| firefox | bad numbers refused with a sentence: letters | ok | "Shards to make" must be a whole number from 1 to 32. |
| firefox | empty secret refused with a sentence | ok | Type the secret to protect in the box at the top first, or make a new random one. |
| firefox | oversized secret refused with a sentence | ok | The secret is 5000 bytes; the limit is 4096 bytes. |
| firefox | secret with accents, emoji and trailing spaces splits and verifies | ok |  |
| firefox | codewords accepted when typed as: exact words | ok |  |
| firefox | codewords accepted when typed as: CAPITALS | ok |  |
| firefox | codewords accepted when typed as: Capitalised Words | ok |  |
| firefox | codewords accepted when typed as: one word per line | ok |  |
| firefox | codewords accepted when typed as: extra spaces and tabs | ok |  |
| firefox | codewords accepted when typed as: numbered list | ok |  |
| firefox | codewords accepted when typed as: commas | ok |  |
| firefox | codewords accepted when typed as: five per line as printed | ok |  |
| firefox | codeword mistake refused: one misspelled word | ok | Check the spelling: word 8 ("tix") is not a codeword; did you mean fix or mix or six or tip?. |
| firefox | ...and the message helps find it: one misspelled word | ok | Check the spelling: word 8 ("tix") is not a codeword; did you mean fix or mix or six or tip?. |
| firefox | codeword mistake refused: two words swapped | ok | All 24 are real codewords, but together they do not add up. Usually two words are in the wrong order, or one was swapped for a different real word. Read them again from the page: left to right, top row first. |
| firefox | ...and the message helps find it: two words swapped | ok | All 24 are real codewords, but together they do not add up. Usually two words are in the wrong order, or one was swapped for a different real word. Read them again from the page: left to right, top row first. |
| firefox | codeword mistake refused: last word missing (23 words) | ok | There are 23 words here, but a key shard has exactly 24. A word is missing: count them against the page, row by row. |
| firefox | ...and the message helps find it: last word missing (23 words) | ok | There are 23 words here, but a key shard has exactly 24. A word is missing: count them against the page, row by row. |
| firefox | codeword mistake refused: one word twice (25 words) | ok | There are 25 words here, but a key shard has exactly 24. There is a word too many: one may be typed twice. |
| firefox | ...and the message helps find it: one word twice (25 words) | ok | There are 25 words here, but a key shard has exactly 24. There is a word too many: one may be typed twice. |
| firefox | codeword mistake refused: the codewords of another shard | ok | These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). |
| firefox | ...and the message helps find it: the codewords of another shard | ok | These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). |
| firefox | codeword mistake refused: nothing typed | ok | Type the 24 codewords printed at the bottom of this key shard's page. |
| firefox | ...and the message helps find it: nothing typed | ok | Type the 24 codewords printed at the bottom of this key shard's page. |
| firefox | after a wrong try, the right codewords still work | ok |  |
| firefox | pasted shard text, exact text: accepted | ok | Key shard stored. Type its codewords below. |
| firefox | pasted shard text, with a space every 4 digits: accepted | ok | Key shard stored. Type its codewords below. |
| firefox | pasted shard text, with line breaks: accepted | ok | Key shard stored. Type its codewords below. |
| firefox | pasted shard text, with spaces around: accepted | ok | Key shard stored. Type its codewords below. |
| firefox | pasted shard text, one digit changed: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| firefox | pasted shard text, cut short: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| firefox | pasted shard text, a web address: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| firefox | pasted shard text, the whole hand-off code: accepted | ok | Key shard hia6akto added and unlocked (the hand-off code carried its codewords). |
| firefox | a key shard of a different backup is refused with a sentence that says so | ok |  / This key shard is for a different backup (ubrk77mr) than the main document (e8uz9poy). Pages only work together if they show the same backup name. A break-glass key shard only works with its own break-glass main document. |
| firefox | with 1 of 2 shards the app says how many more are needed | ok | ["Main document: complete (backup e8uz9poy)","Checksum, compare with the page: hwd1yrebd9jph9x9oug5dhtswbd797htmk3djnmteou81k3srd7e8uz9poy","Key shards unlocked: 1 of 2 (hia6akto)","Next: scan 1 more key shard of backup e8uz9poy."] |
| firefox | the same shard scanned twice is recognised | ok | That code was already scanned. Nothing was added twice. |
| firefox | two shards but no main document: the app says the main document is missing | ok | ["Main document: not scanned yet","Key shards unlocked: 2 of 2 (hia6akto, hwk354ma)","Next: scan the main document. Key shards alone recover nothing."] |
| firefox | main document with one code not scanned: the app says which part is missing | ok | main codes: 4; status: ["Main document: 1 code(s) still to scan","Key shards unlocked: 0 of ?","Next: scan the other code(s) of the main document."] |
| firefox | Receive, shown a printed key shard code instead of a hand-off code: says what to do | ok | That is a code from a printed page. Receive is only for hand-off codes shown on the screen of the device that is splitting. To rebuild a secret from printed pages, use the Recover tab. |
| firefox | Receive, shown a randomness contribution: says so | ok | That is a randomness contribution from another phone. It is used in Split, under "Make a new random secret together", not here. |
| firefox | Receive, shown an unrelated QR code: says so | ok | This is not a tenon hand-off code. Ask the person who is splitting to tap "Hand off by QR" next to your document and scan that screen. |
| firefox | Recover, shown a hand-off code: accepted or explained | ok | ["Main document: not scanned yet","Key shards unlocked: 1 of 2 (hq6mstao)","Next: scan the main document. Key shards alone recover nothing."] |
| firefox | Recover, shown a randomness contribution: explained | ok | That is a randomness contribution from another phone. It is used in Split, under "Make a new random secret together", not for recovery. |
| firefox | Recover, shown the page's version code: explained (not treated as a failure of the page) | ok | That is the page's version code: it only says which tenon version made the page (the Check tab reads it). For recovery, scan the larger codes on the first page. |
| firefox | a photo with no readable code says so | ok | No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| firefox | Make-a-secret, shown a key shard hand-off code: refused with a sentence | ok | That code is not a contribution from another phone. |
| firefox | camera problem (permission refused) is explained in plain words with what to do next | ok | The camera is blocked for this page. Allow it in the browser's settings for this site, then tap "Start camera" again. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| firefox | camera problem (no camera present) is explained in plain words with what to do next | ok | This device has no camera that the browser can use. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| firefox | camera problem (camera busy in another app) is explained in plain words with what to do next | ok | The camera is in use by another app. Close that app, then tap "Start camera" again. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| firefox | browser without camera access is explained | ok | This browser does not give web pages a live camera. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| firefox | camera noise without a camera gives a sentence, and the other sources still work | ok | The camera is not available here. |
| firefox | a secret can still be made without any camera | ok | 43 characters |
| firefox | full recovery by typing only, no camera | ok |  |
| firefox | tapping Split a second time does not silently replace shards already handed out | ok | kept rks4fxoo.  |
| firefox | after a split the secret box cannot be changed by accident (or the screen says the documents hold the old secret) | ok | locked |
| firefox | closing or reloading the page with unsaved documents asks first | ok | the browser will ask before leaving |
| firefox | one accidental tap on 'Finish and forget everything' does not wipe unsaved documents | ok | asks for a second tap: Tap again to forget. 4 documents were never saved or handed off |
| firefox | the second tap does forget everything | ok |  |
| firefox | the list shows which documents have been saved or handed off | ok | marked after saving |
| firefox | 'Make secret' does not silently overwrite a secret already typed | ok | kept; The secret box already holds text that was typed in. Tap "Make secret" again to replace it with a new random secret. |
| firefox | reloading in the middle of a recovery asks first | ok | asks |
| firefox | looking at another tab and coming back keeps the recovery | ok | ["Main document: complete (backup 3q4z9hke)","Checksum, compare with the page: hwd1yref1gow8a7mnhnxmsp1rmsdir1asgd6hh5d8znod5auz3w3q4z9hke","Key shards unlocked: 1 of 2 (hj9do7ye)","Next: scan 1 more key shard of backup 3q4z9hke."] |
| firefox | one accidental tap on 'Forget everything' in Recover does not wipe the progress | ok | asks for a second tap |
| firefox | codewords typed halfway are kept when another page is scanned | ok | ["half typed words",""] |
| firefox | a key shard scanned by mistake can be taken out again | ok | locked now: 1 |
| firefox | saving 2 of 2-needed key shards on one device brings a warning | ok | 2 key shards were saved or shared from this one device, and 2 are enough to open the secret. Until those files are deleted (also from Downloads, the trash and any cloud backup), this device alone defeats the split. Safer: let each holder scan their key shard with "Hand off by QR", or print each page straight away and delete the file. |
| firefox | with nothing in memory, leaving the page is not blocked | ok |  |
| firefox | no script errors on the page | ok |  |

### Poor pictures of a key shard code, on firefox

| Device | Check | Result | What was seen |
|---|---|---|---|
| firefox | the app loads | ok | version 0.1.0 |
| firefox | dense key shard code, clean: read | ok | read |
| firefox | dense key shard code, small (300 px): read | ok | read |
| firefox | dense key shard code, tiny (180 px): read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| firefox | dense key shard code, slightly blurred: read | ok | read |
| firefox | dense key shard code, blurred: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| firefox | dense key shard code, tilted 7 degrees: read | ok | read |
| firefox | dense key shard code, tilted 30 degrees: read | ok | read |
| firefox | dense key shard code, sideways: read | ok | read |
| firefox | dense key shard code, upside down: read | ok | read |
| firefox | dense key shard code, low contrast: read | ok | read |
| firefox | dense key shard code, grainy: read | ok | read |
| firefox | dense key shard code, strong JPEG compression: read | ok | read |
| firefox | dense key shard code, edge cut off: read, or the app says clearly that it could not | ok | read |
| firefox | dense key shard code, a third cut off: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| firefox | dense key shard code, taken at a slight angle: read | ok | read |
| firefox | dense key shard code, taken at a steep angle: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| firefox | dense key shard code, glare spot: read, or the app says clearly that it could not | ok | read |
| firefox | dense key shard code, half in shadow: read | ok | read |
| firefox | dense key shard code, grainy, tilted and compressed together: read, or the app says clearly that it could not | ok | read |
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
| safari | bad numbers refused with a sentence: needed more than made | ok | "Needed to recover" (5) cannot be more than "Shards to make" (3): nobody could ever recover the secret. |
| safari | bad numbers refused with a sentence: zero shards | ok | "Shards to make" must be a whole number from 1 to 32. |
| safari | bad numbers refused with a sentence: 33 shards | ok | "Shards to make" must be a whole number from 1 to 32. |
| safari | bad numbers refused with a sentence: empty numbers | ok | "Shards to make" must be a whole number from 1 to 32. |
| safari | bad numbers refused with a sentence: decimal numbers | ok | "Shards to make" must be a whole number from 1 to 32. |
| safari | bad numbers refused with a sentence: negative | ok | "Needed to recover" must be a whole number, at least 1. |
| safari | bad numbers refused with a sentence: 9 break-glass copies | ok | Break-glass copies must be a whole number from 0 to 8. |
| safari | bad numbers refused with a sentence: letters | ok | "Shards to make" must be a whole number from 1 to 32. |
| safari | empty secret refused with a sentence | ok | Type the secret to protect in the box at the top first, or make a new random one. |
| safari | oversized secret refused with a sentence | ok | The secret is 5000 bytes; the limit is 4096 bytes. |
| safari | secret with accents, emoji and trailing spaces splits and verifies | ok |  |
| safari | codewords accepted when typed as: exact words | ok |  |
| safari | codewords accepted when typed as: CAPITALS | ok |  |
| safari | codewords accepted when typed as: Capitalised Words | ok |  |
| safari | codewords accepted when typed as: one word per line | ok |  |
| safari | codewords accepted when typed as: extra spaces and tabs | ok |  |
| safari | codewords accepted when typed as: numbered list | ok |  |
| safari | codewords accepted when typed as: commas | ok |  |
| safari | codewords accepted when typed as: five per line as printed | ok |  |
| safari | codeword mistake refused: one misspelled word | ok | All 24 are real codewords, but together they do not add up. Usually two words are in the wrong order, or one was swapped for a different real word. Read them again from the page: left to right, top row first. |
| safari | ...and the message helps find it: one misspelled word | **PROBLEM** | All 24 are real codewords, but together they do not add up. Usually two words are in the wrong order, or one was swapped for a different real word. Read them again from the page: left to right, top row first. |
| safari | codeword mistake refused: two words swapped | ok | All 24 are real codewords, but together they do not add up. Usually two words are in the wrong order, or one was swapped for a different real word. Read them again from the page: left to right, top row first. |
| safari | ...and the message helps find it: two words swapped | ok | All 24 are real codewords, but together they do not add up. Usually two words are in the wrong order, or one was swapped for a different real word. Read them again from the page: left to right, top row first. |
| safari | codeword mistake refused: last word missing (23 words) | ok | There are 23 words here, but a key shard has exactly 24. A word is missing: count them against the page, row by row. |
| safari | ...and the message helps find it: last word missing (23 words) | ok | There are 23 words here, but a key shard has exactly 24. A word is missing: count them against the page, row by row. |
| safari | codeword mistake refused: one word twice (25 words) | ok | There are 25 words here, but a key shard has exactly 24. There is a word too many: one may be typed twice. |
| safari | ...and the message helps find it: one word twice (25 words) | ok | There are 25 words here, but a key shard has exactly 24. There is a word too many: one may be typed twice. |
| safari | codeword mistake refused: the codewords of another shard | ok | These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). |
| safari | ...and the message helps find it: the codewords of another shard | ok | These are valid codewords, but not the codewords of this key shard. Each key shard has its own 24 words: use the ones printed on the same page as the code you scanned (compare the checksum shown here with the page). |
| safari | codeword mistake refused: nothing typed | ok | Type the 24 codewords printed at the bottom of this key shard's page. |
| safari | ...and the message helps find it: nothing typed | ok | Type the 24 codewords printed at the bottom of this key shard's page. |
| safari | after a wrong try, the right codewords still work | ok |  |
| safari | pasted shard text, exact text: accepted | ok | Key shard stored. Type its codewords below. |
| safari | pasted shard text, with a space every 4 digits: accepted | ok | Key shard stored. Type its codewords below. |
| safari | pasted shard text, with line breaks: accepted | ok | Key shard stored. Type its codewords below. |
| safari | pasted shard text, with spaces around: accepted | ok | Key shard stored. Type its codewords below. |
| safari | pasted shard text, one digit changed: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| safari | pasted shard text, cut short: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| safari | pasted shard text, a web address: refused with a sentence | ok | This is not a code from a tenon or paperback document. If you typed or pasted it, a character is missing or wrong: compare it with the page. |
| safari | pasted shard text, the whole hand-off code: accepted | ok | Key shard hq97cn7a added and unlocked (the hand-off code carried its codewords). |
| safari | a key shard of a different backup is refused with a sentence that says so | ok |  / This key shard is for a different backup (kzxbp54h) than the main document (nqhnf41y). Pages only work together if they show the same backup name. A break-glass key shard only works with its own break-glass main document. |
| safari | with 1 of 2 shards the app says how many more are needed | ok | ["Main document: complete (backup nqhnf41y)","Checksum, compare with the page: hwd1yre85ej4wa8u91574rpihfqizoqsccrcn9fcie5751z3g75nqhnf41y","Key shards unlocked: 1 of 2 (hq97cn7a)","Next: scan 1 more key shard of backup nqhnf41y."] |
| safari | the same shard scanned twice is recognised | ok | That code was already scanned. Nothing was added twice. |
| safari | two shards but no main document: the app says the main document is missing | ok | ["Main document: not scanned yet","Key shards unlocked: 2 of 2 (hq97cn7a, hpaummjy)","Next: scan the main document. Key shards alone recover nothing."] |
| safari | main document with one code not scanned: the app says which part is missing | ok | main codes: 4; status: ["Main document: 1 code(s) still to scan","Key shards unlocked: 0 of ?","Next: scan the other code(s) of the main document."] |
| safari | Receive, shown a printed key shard code instead of a hand-off code: says what to do | ok | That is a code from a printed page. Receive is only for hand-off codes shown on the screen of the device that is splitting. To rebuild a secret from printed pages, use the Recover tab. |
| safari | Receive, shown a randomness contribution: says so | ok | That is a randomness contribution from another phone. It is used in Split, under "Make a new random secret together", not here. |
| safari | Receive, shown an unrelated QR code: says so | ok | This is not a tenon hand-off code. Ask the person who is splitting to tap "Hand off by QR" next to your document and scan that screen. |
| safari | Recover, shown a hand-off code: accepted or explained | ok | ["Main document: not scanned yet","Key shards unlocked: 1 of 2 (hgytefto)","Next: scan the main document. Key shards alone recover nothing."] |
| safari | Recover, shown a randomness contribution: explained | ok | That is a randomness contribution from another phone. It is used in Split, under "Make a new random secret together", not for recovery. |
| safari | Recover, shown the page's version code: explained (not treated as a failure of the page) | ok | That is the page's version code: it only says which tenon version made the page (the Check tab reads it). For recovery, scan the larger codes on the first page. |
| safari | a photo with no readable code says so | ok | No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| safari | Make-a-secret, shown a key shard hand-off code: refused with a sentence | ok | That code is not a contribution from another phone. |
| safari | camera problem (permission refused) is explained in plain words with what to do next | ok | The camera is blocked for this page. Allow it in the browser's settings for this site, then tap "Start camera" again. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| safari | camera problem (no camera present) is explained in plain words with what to do next | ok | This device has no camera that the browser can use. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| safari | camera problem (camera busy in another app) is explained in plain words with what to do next | ok | The camera is in use by another app. Close that app, then tap "Start camera" again. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| safari | browser without camera access is explained | ok | This browser does not give web pages a live camera. You can still go on: tap "Use a photo" to take or pick a picture of the code, or type the text where a text box is offered. |
| safari | camera noise without a camera gives a sentence, and the other sources still work | ok | The camera is not available here. |
| safari | a secret can still be made without any camera | ok | 43 characters |
| safari | full recovery by typing only, no camera | ok |  |
| safari | tapping Split a second time does not silently replace shards already handed out | ok | kept 3geygaro.  |
| safari | after a split the secret box cannot be changed by accident (or the screen says the documents hold the old secret) | ok | locked |
| safari | closing or reloading the page with unsaved documents asks first | ok | the browser will ask before leaving |
| safari | one accidental tap on 'Finish and forget everything' does not wipe unsaved documents | ok | asks for a second tap: Tap again to forget. 4 documents were never saved or handed off |
| safari | the second tap does forget everything | ok |  |
| safari | the list shows which documents have been saved or handed off | ok | marked after saving |
| safari | 'Make secret' does not silently overwrite a secret already typed | ok | kept; The secret box already holds text that was typed in. Tap "Make secret" again to replace it with a new random secret. |
| safari | reloading in the middle of a recovery asks first | ok | asks |
| safari | looking at another tab and coming back keeps the recovery | ok | ["Main document: complete (backup 6wen9pyy)","Checksum, compare with the page: hwd1yre87swpb4au5resku991g8kamayfj4j38iwqkjwfzy7muo6wen9pyy","Key shards unlocked: 1 of 2 (h5zeepyo)","Next: scan 1 more key shard of backup 6wen9pyy."] |
| safari | one accidental tap on 'Forget everything' in Recover does not wipe the progress | ok | asks for a second tap |
| safari | codewords typed halfway are kept when another page is scanned | ok | ["half typed words",""] |
| safari | a key shard scanned by mistake can be taken out again | ok | locked now: 1 |
| safari | saving 2 of 2-needed key shards on one device brings a warning | ok | 2 key shards were saved or shared from this one device, and 2 are enough to open the secret. Until those files are deleted (also from Downloads, the trash and any cloud backup), this device alone defeats the split. Safer: let each holder scan their key shard with "Hand off by QR", or print each page straight away and delete the file. |
| safari | with nothing in memory, leaving the page is not blocked | ok |  |
| safari | no script errors on the page | ok |  |

### Poor pictures of a key shard code, on safari

| Device | Check | Result | What was seen |
|---|---|---|---|
| safari | the app loads | ok | version 0.1.0 |
| safari | dense key shard code, clean: read | ok | read |
| safari | dense key shard code, small (300 px): read | ok | read |
| safari | dense key shard code, tiny (180 px): read, or the app says clearly that it could not | ok | read |
| safari | dense key shard code, slightly blurred: read | ok | read |
| safari | dense key shard code, blurred: read, or the app says clearly that it could not | ok | read |
| safari | dense key shard code, tilted 7 degrees: read | ok | read |
| safari | dense key shard code, tilted 30 degrees: read | ok | read |
| safari | dense key shard code, sideways: read | ok | read |
| safari | dense key shard code, upside down: read | ok | read |
| safari | dense key shard code, low contrast: read | ok | read |
| safari | dense key shard code, grainy: read | ok | read |
| safari | dense key shard code, strong JPEG compression: read | ok | read |
| safari | dense key shard code, edge cut off: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| safari | dense key shard code, a third cut off: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| safari | dense key shard code, taken at a slight angle: read | ok | read |
| safari | dense key shard code, taken at a steep angle: read, or the app says clearly that it could not | ok | NOT read. App said: No QR code could be read in that photo. Take it again with one code filling most of the picture: sharp, flat, evenly lit and whole (all four edges of the code visible). |
| safari | dense key shard code, glare spot: read, or the app says clearly that it could not | ok | read |
| safari | dense key shard code, half in shadow: read | ok | read |
| safari | dense key shard code, grainy, tilted and compressed together: read, or the app says clearly that it could not | ok | read |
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
| chrome-phone, pretend camera filming the main page | the live camera reads the main document from a filmed page | ok | ["Main document: complete (backup po9ftrxa)","Checksum, compare with the page: hwd1yreynqfdpfun7wcdk3m69n7pk66wa5d4hoejazukx4fsjxfpo9ftrxa","Key shards unlocked: 0 of 2","Next: scan 2 more key shards of backup po9ftrxa."] |
| chrome-phone, pretend camera filming the main page | camera noise is added to the randomness pool | ok | added |
| chrome-phone, pretend camera filming the main page | no script errors on the page | ok |  |
| chrome-phone, pretend camera filming the shard page | the app loads | ok | version 0.1.0 |
| chrome-phone, pretend camera filming the shard page | the live camera opens and shows a picture | ok | 1280x720 |
| chrome-phone, pretend camera filming the shard page | the live camera reads the dense key shard code from a filmed page | ok | {"status":["Main document: not scanned yet","Key shards unlocked: 0 of ?","Next: type the 24 codewords for the key shard below and tap Unlock."],"locked":1,"ready":false,"error":"","message":"Key shard stored. Type its codewords below."} |
| chrome-phone, pretend camera filming the shard page | camera noise is added to the randomness pool | ok | added |
| chrome-phone, pretend camera filming the shard page | no script errors on the page | ok |  |
| firefox, pretend camera showing a test pattern | the app loads | ok | version 0.1.0 |
| firefox, pretend camera showing a test pattern | the live camera opens and shows a picture | ok | 1920x1080 |
| firefox, pretend camera showing a test pattern | camera noise is added to the randomness pool | ok | added |
| firefox, pretend camera showing a test pattern | no script errors on the page | ok |  |
