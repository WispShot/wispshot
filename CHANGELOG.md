# Changelog

## [Unreleased]

## [0.5.0] - 2026-12-25

1.0 is postponed until it has had more testing; these changes don't have to wait for it. If you installed
1.0.0-rc.1, install 0.5.0 from this page yourself: the update check sees the release candidate as the newer one.

### Added

- When WispShot crashes, it keeps a short report on your PC and offers to open a GitHub issue with it filled in.
  Nothing is sent by itself. (First in 1.0.0-rc.1.)

### Changed

- *Hide sensitive info* (`Ctrl+B`) covers what it finds with solid grey instead of blurring it. The Blur and Pixelate
  tools stay as they were.
- *Hide sensitive info* finds more: phone numbers written as 532 123 45 67, ten-digit numbers on a line that says
  phone, API keys inside a longer word (`NAME=key`, in quotes, in a link), and numbers and keys in which Windows OCR
  mixes up 0 and O or 1 and l.
- Copy, save, pin, upload and *Copy text* wait until the search for sensitive info is done, and it covers selections
  of any size.
- wispshot.ini uses clearer names (`[screenshots]`, `[state]`). Your settings carry over. (First in 1.0.0-rc.1.)

### Fixed

- *Hide sensitive info* covers the right place when there is only a little text in the selection.
- *Copy text* (OCR) leaves out what you have hidden, blurred or pixelated, also in the history.
- The arrow keys no longer move or stretch the selection past the edge of the screen.

## [1.0.0-rc.1] - 2026-12-18

The release candidate for 1.0. If nothing serious turns up in the next weeks, this becomes 1.0.0 with no further
changes beyond fixes. Installed copies on 0.4.x are not offered this version; install it from this page to try it.

### Added

- When WispShot crashes, it keeps a short report on your PC (version, which part stopped and where; nothing from
  your screen) and shows a notification. Clicking it opens a GitHub issue with the report filled in, so you can
  read it and decide whether to send it. Nothing is sent by itself.
- PRIVACY.md and SECURITY.md, and issue forms for bug reports and ideas.

### Changed

- wispshot.ini: the `[output]` section is now `[screenshots]`, and the values WispShot keeps for itself
  (`snipping_restore`, `upload_asked`) are in a new `[state]` section. Your settings carry over: the file takes
  the new names the next time WispShot saves it, and your comments stay where they were.

## [0.4.5] - 2026-12-18

### Added

- **Copy as soon as you select** (Settings > Capture, off by default): letting go of the mouse copies the
  selection right away, without the editor. To edit it after all, click the notification that follows, or
  *Edit the last screenshot* in the tray menu: the editor opens with the image where it was taken.

## [0.4.4] - 2026-11-24

### Added

- Settings has a search box: start typing anywhere in the window to find a setting or a shortcut by its name, its
  description or its key (accents optional, so "kisayol" finds "Kısayol"). Shortcuts and switches can be changed
  right in the results; any other result (or Enter for the first one) opens its page and outlines the setting.
  Esc clears the search.

### Fixed

- Start with Windows: when the taskbar is not ready yet at sign-in, the tray icon is retried for a minute
  instead of staying missing (WispShot ran, but looked as if it had not started).
- Start with Windows shows On only when Windows will really start this copy: not when it was turned off under
  Task Manager / Settings > Apps > Startup (turning it on in WispShot now turns that back on too), and not when
  the entry points to another copy.
- A portable copy moved to another folder points the Start with Windows entry to its new place.

## [0.4.3] - 2026-11-12

### Added

- The portable copy updates itself too: *Install* downloads the portable zip, checks it against the release's
  SHA256SUMS.txt, swaps the exe in its folder and starts it again (settings stay). A folder WispShot cannot write
  to still opens the download page.

### Changed

- Settings > Shortcuts > programs: each shortcut line now says who gets the key while that program is in front,
  with a WispShot | Program choice, instead of a switch that read as "this shortcut is on".

### Fixed

- Settings > About > *Check now* shows what it found on the card itself (newest version, the new version with an
  Install button, or why it could not check). Before, it relied on a tray notice that did not come when
  the daily check had already announced that version, so the button seemed to do nothing.
- Quitting from the tray also closes an open Settings window.

## [0.4.2] - 2026-11-12

### Added

- *Hide sensitive info* (`Ctrl+B`) also blurs Turkish tax numbers (VKN, 10 digits with their check digit) on lines
  that say so ("VKN", "Vergi No", "Kimlik No", "V.D.", "Tax ID"), so order and document numbers of the same length
  stay.

### Changed

- WispShot's own colors: the settings, the tray menu and the editor toolbar use an indigo from the logo instead of
  the Windows accent, the selected page is marked with the logo's gradient, and the "Saved" notice is a small
  card that matches the window.
- The editor toolbar is shorter and follows the light or dark theme. It shows six
  tools, the color, undo and redo, Pin, Save, Close and a labeled Copy button; the other tools and actions open
  from two "more" buttons in small panels that match the bar (actions with their names and shortcuts). The
  colors open from the color dot instead of a second row. Choose what sits on the bar under *Settings >
  Capture > On the editor toolbar* (`[editor] toolbar_tools`, `toolbar_actions`).
- Settings > Shortcuts: a row of buttons under the title jumps to each section (Programs, Global, Editing, Video,
  Pinned), so the list no longer has to be scrolled through. The groups have clearer names (*Global shortcuts*, *Screenshot editing*, *Drawing on a video recording*), and *Turn shortcuts off in some programs* says plainly which
  shortcuts are off while each program is in front. Each program folds into one line that lists them and opens
  with a click.
- Settings > Screenshots: *Upload to the internet* and *Add a frame* (was *Share frame*) list their choices one
  under the other, each with a line on what it does; the frame choices show a small picture of the result.

### Fixed

- Text recognition also looks at your keyboard layouts. Many work PCs run an English Windows with a Turkish
  keyboard added under English; Turkish wasn't in the language list there, so text was read with the English
  engine ("Günaydln", "Mü9teri"). Now the Turkish engine reads it, or, if Windows has no Turkish text recognition
  pack, a notice says how to add it.
- A notice opens only an upload link or a file that exists, whatever another program sends the tray.

## [0.4.1] - 2026-11-12

### Added

- *Take screenshots with Print Screen* (Settings > Shortcuts): Print Screen opens WispShot instead of the Windows
  screen capture. WispShot turns off that Windows setting for you (it applies at once), and turning the switch off
  again, or uninstalling, gives the key back.
- Updates: once a day WispShot asks GitHub whether a new version is out and says so from the tray. One click
  downloads the setup, checks it against the release's SHA-256 list, installs it silently and starts WispShot
  again; your settings stay. The portable copy opens the release page. Turn it off under *Settings > General*
  (`[general] check_updates`). The check runs in a short-lived process, so the tray app stays as small as before.
  Coming from 0.4.0 this is a one-time manual install, after that it updates itself. *Settings > About* has a
  *Check now* button.
- Programs that keep their own keys (*Settings > Shortcuts*): while one of them is in front, the shortcuts you
  choose for it go to that program (SAP uses F1, F3 and Shift+F1, which are also WispShot's defaults), and they
  come back as soon as you switch away. Switch the others off and they keep working there, so you can still
  take a screenshot in SAP with, say, `Ctrl+Shift+F1`. *Add program* lists the open programs by name and icon, or
  finds the program file. In the ini: `[hotkeys] pause_in_apps = C:\...\saplogon.exe | capture record, excel.exe`.

### Fixed

- Settings: a description next to a wide row of options (*Delete old captures*, *Upload*) was cut off; the
  options now sit under it.
- On a new install `wispshot.ini` stayed empty until a setting was changed in the window (since 0.4.0).

### Changed

- The tray menu says *Record a video* instead of *Record an area*.
- Text recognition (OCR) reads Turkish and other languages with extra letters much better. It used to read with
  only the first language in your Windows list, so Turkish text on an English Windows came out garbled. Now it
  reads with your other Latin-script language first and switches to English when the text turns out to be
  English. Small screen text is enlarged smoothly before reading, which helps most at 8 pt and below. To pick one
  language yourself, set `[capture] ocr_language` (for example `tr` or `en-US`).
  When Windows has no text recognition pack for your language, a notice says so once; clicking it opens the
  language settings where you can download it.

## [0.4.0] - 2026-11-12

### Added

- Upload (`Ctrl+U` or the new button in the editor): the capture goes to an image host that needs no account or
  key, and the link is copied to the clipboard. Clicking the notice opens it. Choose the host under
  *Settings > Screenshots*: Uguu (deleted after 3 hours; run by Pomf AB in Sweden, which keeps no download logs
  and forgets the uploader's IP when the file expires) or Litterbox (1 or 3 days). `[upload] host = custom` with
  a `url` sends it to your own server instead. Nothing is sent until you press Upload, and the first upload asks
  first, while the editor is still open (No takes you back to it). Uses WinHTTP, which is part of Windows.

### Changed

- Editing `wispshot.ini` by hand applies as soon as you save it; no restart needed.

## [0.3.0] - 2026-11-11

### Added

- Select several drawings in the editor and move or delete them together: `Ctrl` + click adds or removes one,
  `Ctrl` + drag on empty space selects with a rectangle, `Ctrl+Shift+A` selects them all. Undo takes it back in
  one step.
- Delayed screenshot: `Ctrl+Shift+F1` (or the tray menu) counts down 3 seconds, then opens the editor, so you
  can open a menu or tooltip first. Press it again to cancel. The delay (3, 5 or 10 seconds) is under
  *Settings > Capture*.
- Choose the file format: PNG, JPG, BMP or TIFF for screenshots (*Settings > Screenshots*), MP4 or GIF for
  recordings (*Settings > Video*). The save dialog starts with the chosen format. A GIF is made from the recording
  when it ends, with one shared palette, only the changed part of each frame stored, and frames that don't
  change merged. JPG quality and GIF frame rate and width can be set in `wispshot.ini`. Everything uses the
  encoders built into Windows; nothing extra is bundled.
- Scrolling capture (`Ctrl+L` or the new button in the editor): scroll a long page inside the selected area and
  the frames are stitched into one tall image, copied to the clipboard and pinned. *Auto* scrolls by itself and
  stops at the end of the page. A sticky header or footer appears once. `Enter` finishes, `Esc` cancels.
- A pin larger than the screen opens shrunk to fit.
- Capture history, off by default (*Settings > Capture*, or *Capture history* in the tray menu). Finished
  captures are kept in `%LOCALAPPDATA%\WispShot\history` (the last 100, at most 500 MB, both adjustable in
  `wispshot.ini`). Windows OCR reads the text in each one in the background, so the history window can search
  inside the pictures. Click copies, double-click pins, right-click offers copy as file, show in folder and
  delete. Nothing is kept while the history is off. *Delete old captures* removes the ones older than a day, a
  week, a month or three months, also when the history has been turned off since.
- Hide sensitive info (`Ctrl+B` or the shield button in the editor): Windows OCR reads the selection and every
  e-mail address, phone number, IBAN, card number, Turkish ID number (T.C. kimlik no) and API key or token is
  blurred, as one undo step. IBANs, cards and ID numbers must pass their checksum, so amounts, dates and order
  numbers stay as they are.
- Share frame (*Settings > Screenshots*): copied and saved screenshots get a margin, rounded corners and a soft
  shadow on a color, light or dark background. `F` in the editor switches it for one capture.
- A *Support WispShot* card with a Sponsor button on *Settings > About*, and *Support WispShot* in the tray menu.
- Ruler tool (`U`): a line labelled with its length in pixels (and width × height when it is diagonal).

## [0.2.1] - 2026-11-11

### Fixed

- Shortcuts now step aside for games that go full screen a moment after they start (for example Counter-Strike 2).
  Before, the capture key could still reach WispShot and pull the game out of full screen. WispShot now ignores a
  shortcut pressed while a full-screen app is in front.

## [0.2.0] - 2026-11-10

First public release.

- Region, window and element capture on a global shortcut, with a magnifier and color picker
- Annotations: rectangle, ellipse, arrow, line, pen, highlighter, text, numbered steps, blur and pixelate;
  move, delete and re-edit them; unlimited undo
- Copy, copy as a file, save (PNG, JPG, BMP), pin to screen, OCR with the engine built into Windows
- Area recording to MP4 (H.264, hardware encoder) and drawing on a recording while it runs
- Every shortcut can be changed; English and Turkish interface; light and dark theme
- Shortcuts step aside while a full-screen app is in front
- Installer (per-user, no admin rights) and portable zip, x64

The files aren't code-signed yet; see the README for how to check a download.
