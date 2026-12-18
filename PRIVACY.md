# Privacy

WispShot runs on your PC and keeps what you capture there. It has no account, no analytics, no telemetry and no
ads, and it never sends your screenshots, recordings or settings anywhere unless you ask it to.

## What stays on your PC

- Screenshots and recordings go to the folders you choose in Settings, or to the clipboard.
- The capture history (off by default) keeps your last captures in `%LOCALAPPDATA%\WispShot\history`, with the
  text WispShot read in them so you can search. Text recognition (OCR) uses the OCR built into Windows, on your PC.
- Settings are in `wispshot.ini`, next to the program or in `%APPDATA%\WispShot`.
- Temporary files (for example the last quick copy, so you can still edit it) are in `%TEMP%\WispShot`; WispShot
  deletes the ones older than a day when it starts.
- If WispShot crashes, a short report (the version, which part of WispShot stopped and where in the code; no
  images and no text from your screen) is written to `%LOCALAPPDATA%\WispShot\crash.txt`. It is not sent anywhere.
  A notification offers to open a GitHub issue page with the report filled in; you see it there and decide whether
  to send it. An error message in it can name a file path (which may include your Windows user name): look before
  you send, and remove what you don't want public.

## When WispShot uses the internet

**Update check (on by default).** Once a day WispShot asks `github.com/WispShot/wispshot/releases/latest` which
version is the newest. When you choose to install an update, it downloads it from the same GitHub releases page
and checks its SHA-256 before running it. GitHub sees your IP address and the request, as with any visit to
GitHub ([GitHub's privacy statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement)).
You can turn this off in Settings > General > *Check for updates*.

**Upload (only when you press it).** *Upload and copy the link* sends that one image to the service you picked in
Settings > Screenshots, and nothing else. The first time, WispShot asks before anything leaves your PC. Anyone with
the link can open the image until the service deletes it:

- [Uguu](https://uguu.se) (default): deleted after 3 hours
- [Litterbox](https://litterbox.catbox.moe): deleted after 24 or 72 hours
- or your own server, if you set one in `wispshot.ini`

Those services have their own terms and privacy rules. WispShot does not upload anything on its own.

**Links you click.** Buttons such as *Sponsor* or a link in a notification open your web browser; WispShot itself
does not send anything.

## Questions

Open an issue at <https://github.com/WispShot/wispshot/issues>.
