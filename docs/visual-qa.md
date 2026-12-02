# Official Beeper comparison protocol

Codespaces Linux GUI QA is supplementary to native Fedora and Windows testing.
The desktop-lite devcontainer is proposed, not yet provisioned. Confirm remaining
free compute/storage allowance before starting or rebuilding. Keep port 6080
private; never publish VNC or the Beeper API port. Use a dedicated test account,
not a personal profile, and never copy credentials into the repository.
Obtain the official AppImage from Beeper's distribution channel, record version
and SHA256, and run without disabling security protections. If incompatible,
record the error rather than claiming a successful launch.

Compare official and native clients sequentially at identical resolution, scale,
theme and fixture data. Record version, OS, screenshot evidence (synthetic
content only), interaction steps, expected/actual result and status. Measure
whole-process-tree PSS/RSS and CPU after warmup, idle and active workloads;
record virtual display overhead separately. Stop the Codespace after testing.
Windows WinUI 3 and Fedora desktop integration need actual platform validation.

| Feature group | Official observed | Native tested | Status |
|---|---|---|---|
| Login and account management | No | No | Pending |
| Inbox, navigation, filters, search | No | No | Pending |
| Send, reply, edit, delete, forward | No | No | Pending |
| Reactions, stickers, emoji | No | No | Pending |
| Media, voice, file attachments | No | No | Pending |
| Archive, pin, reminders, labels | No | No | Pending |
| Settings, themes, shortcuts | No | No | Pending |
| Menus, hover, animation, accessibility | No | No | Pending |
| Notifications, tray, OS integration | No | No | Pending |
| Offline, reconnect, synchronization | No | No | Pending |
| Network-specific capabilities | No | No | Pending |
| Process-tree resource comparison | No | No | Pending |

Expand each group into individual interactions after observing the official
app. API route tests do not count as live verification.
