# Feature audit plan

Every feature begins UNVERIFIED; API operations are candidates, not proof of UX parity. For each feature record OS, network, official app version, observed behavior, API operation(s), permission/license constraints, implementation and regression test.

Initial inventory: account login and verification; network onboarding and reconnect; multiple accounts; unified inbox; merged contacts; unread and mentions; pin, mute, archive, folders and labels; reminders; search; drafts; edit/delete/reply/forward; reactions; typing and receipts; attachments, voice messages, stickers, GIFs and media playback; notification quick replies; keyboard shortcuts; tray and autostart; accessibility; theme, font and density; offline cache; calls; network-specific actions; premium capability boundaries; settings and updates.

Inspect official app on both OSes with a test account before any feature is marked supported. No real messages or secrets in fixtures. For every action compare output and event behavior; do not assume an OpenAPI endpoint covers all variants.
