# Crust desktop review

Double-click **Try Crust.cmd** on Windows, or run `python3 scripts/preview_desktop.py` from the checkout on Linux after building the release binary. Four local IRC rooms receive new messages every four seconds. The preview uses the desktop-preview profile. Close Crust to stop the server. The regular executable opens your usual profile.

## Screen coverage

The initial source pass found 537 control and tooltip construction sites. The [control index](DESKTOP_CONTROLS.tsv) records the file, line, containing function, control and nearby literal for the revised interface, including the Lua registrations detected in source. Repeated message rows and plugin-provided labels are driven by data. The table pairs the widget paths with their entry points and the checks actually run. Runtime checks used synthetic rooms and test accounts.

| Surface and implementation | How to open it | Actions and states to check | Verification |
| --- | --- | --- | --- |
| Root window, toolbar, sidebar and tabs · app, channel_list, chrome | Start Crust, use the layout controls or overflow menu | Join, switch, reorder, close, mute offline tabs, move between mentions, unread and live rooms. Resize until toolbar actions move to the menu. | Windows opened paperclub and workshop from the sidebar and the tab strip. Frame tests check the name inset and vertical center across Twitch, IRC and Kick, select a room by its unread badge and close only the selected tab. Other checks cover hidden rows, narrow menus, keyboard focus and both themes. |
| Quick switch and join · app, join_dialog | Ctrl+K, plus button or Join in the menu | Filter by service, switch with arrows and Enter, cancel, enter a room or server address, recover from invalid input or a disabled integration. | Pointer tests click the result name, service and unread count. Keyboard tests cover filtering, arrow selection beyond the visible rows, Escape from a focused result and scrolling. Join parsing and validation use provider-specific cases. |
| Split workspace · pane_layout, split_header, classic_drafts | Drag a tab, use the header menu or Ctrl+Alt+R/D | Split a duplicate, nest, resize, focus, reorder, close others, reopen and restore. Check the focused draft and each pane’s search and scroll position. | Windows split a real IRC view. Layout tests cover nested dividers, duplicate panes, drafts, focus, drag/reorder and restart snapshots. |
| Windows and overlays · detached_chats | Header options → Open in new window, Open overlay or Manage chat windows | Resize, search, type, switch interaction, change opacity, park offscreen, reset position, return a tab, close/reopen and restart. | Windows opened and resized a separate chat. Position restore ran on two monitors. Tests cover offscreen overlay recovery, click-through and closed-window drafts. |
| Channel transcript · message_list, info_bars, hype_train_banner, shared_chat_banner | Join a channel, scroll, hover a link or right-click a row | Select and copy, inspect badges, reply, open a thread, moderate, follow a link, expand collapsed text, pause and return to live. Check earlier history, late images, deletions, first messages, room modes, raids, pinned and shared messages. | Windows and Linux IRC traffic. Row tests cover retention, resize, height estimates, history prepend, pause, deleted messages, pinned/shared banners and keyboard return to live. Public live events were not replayed. |
| Rich content and previews · image_cache, sender_cosmetics, name_paint, message_list/preview | Hover an emote, name, badge, link or reply | Decode static/animated media, stack layers, follow sender and provider changes, handle missing media and suppress previews in streamer mode. | Image loader and message renderer tests cover static/animated images, layer order, first-frame decode, eviction and missing media. Rich-provider states use fixtures. |
| Chat and reply drafts · chat_input, composer_routing, classic_drafts | Select chat, reply from a row, or open a detached view | Type, paste, select, spellcheck, complete a name/command/emote, recall history, switch views, submit or keep text. Check IME, limits, late upload, rejected send, account change and newer drafts. | UI frame tests exercise Unicode, keyboard ownership, history, custom send keys and IME events. Routing tests exercise late uploads and send rejection after edits, account switches and view changes. |
| Failed messages · unsent_messages | Submit during a disconnect or close the originating pane before the reply arrives | Inspect the reason, copy, restore or dismiss. Check several queued failures and account ownership. | Queue and draft tests cover restore to the original owner, copy, dismiss and preservation of newer text and replies. |
| Search and saved filters · message_search, global_search, pane_filters, filter_editor | Channel header, Ctrl+F, Ctrl+Shift+F or header filters | Enter a query in the workspace, open sender and regex filters, page older history, navigate results and jump to a message. Check empty, invalid, in progress and exhausted states. | Frame tests cover focus, invalid expressions, saved predicates and reopening with the query intact. Windows UI Automation opened both bars in the same window and repeated channel search at narrow width. In Linux X11, a click focused the editor, typing filtered chat, Enter jumped to a cross-channel result and search stayed inside a detached chat. |
| Mentions, live channels, picker · mentions, live_feed, emote_picker | Use the pinned navigation rows or Ctrl+E | Jump to a channel, refresh, select a provider, search emoji and emotes, favorite, reuse recents and insert at the caret. Check empty libraries, failed refresh and narrow panes. | Picker tests cover Tab navigation, truncation, emoji insertion, favorites and recents. Feed and mention lists use fixture events. |
| Threads and whispers · reply_thread, app | Message menu → thread, toolbar → Whispers, user card → whisper | Follow a thread, switch recipients, type and retry failed sends. Check absent parents, closed channels, missing account and late replies. | Whisper and thread tests cover rejected sends, switched recipients, caret selection and an unavailable parent. External whispers require signed-in accounts. |
| Accounts, sign-in and browser session · account_switcher, login_dialog, auth, webview-host | Account button or Settings → Integrations | Add, remove, switch, validate, refresh and cancel. Check pending, expired, offline and denied states, browser close and sign-out. | Login, session expiry and token validation use local test state. The local browser IPC smoke check exercises the sidecar. Provider sign-in needs an interactive account. |
| People and moderation · user_profile_popup, app, commands | Click a name or open moderation tools in a moderated channel | Inspect recent messages, ban, warn, timeout, approve/deny AutoMod, inspect low-trust users and unban requests. Check action target, stale permissions, queue selection, empty/error results and keyboard actions. | Moderation frame tests cover queue filters, keyboard approval, permissions and narrow user cards. No public moderation action was sent. |
| Creator commands · commands, runtime, info_bars | Slash completion or owner/mod menu | Create and resolve polls and predictions, manage rewards and redemptions, view points and notices. Check role and service capability. | Command, permission and event tests for polls, predictions, AutoMod and unban requests. Full creator actions need a suitably authorized channel. |
| Settings navigation and appearance · settings_page | Ctrl+, then search or select a group | Change theme, chat/interface scale, font overrides, layout, live indicators, tabs and window settings. Check narrow dropdown navigation, focus, close and reopen. | Windows opened Appearance and visited each settings page. Frame tests cover search, hidden settings, keyboard capture and constrained sizes. |
| Rules, shortcuts and data · settings_page, filter_editor | Chat, Highlights, Filters, Nicknames, Ignores, Commands, Channels, Hotkeys | Edit, remove, validate, save and restore rules, history retention, autocomplete, dictionary, presets and shortcuts. Exercise conflicts, invalid regex and keyboard capture. | Settings tests cover edits, save/restore, key conflicts, modal focus and returning to the originating page. |
| External tools, notifications and integrations · settings_page, sound, uploader | Notifications, Streamer mode, Integrations, External tools, chat upload actions | Configure alerts, preview audio, suppress sensitive content, enter a file path, drop or paste an upload, handle failure and open external players. | Upload and path handling use routed events and temporary files. The native upload entry points are paste and drop. Hosted pages and external apps own any file picker they open. Native desktop notifications and external player handoff still need a configured session. |
| Plugins · plugin_ui, runtime/plugins, plugins/ | Plugins settings, registered window/menu/command or host panel | Reload a plugin, edit text, toggles and choices, trigger a callback, close a window and handle an unavailable surface. Include all example registration slots. | Lua example-load tests, host panel callbacks, settings and window snapshots. Remote plugins can supply additional controls at runtime. |
| Diagnostics, updates and recovery · analytics, irc_status, perf, loading_screen, crash_viewer, updater | Toolbar overflow, startup, Settings → Updates, or reopen after an abnormal exit | Refresh, export, inspect logs, open reports, copy, delete, cancel, restore, check/download/skip/install. Verify failures and small windows. | Both package workflows, local browser smoke check, crash-file and updater fixtures. Crash Viewer tests exercise a failed deletion, narrow footer and restart request. Installing a public update was outside this local preview. |


## Reference workflows

Reference A and Reference B both have recursive split insertion, relative placement and focus traversal. Both lay out visible messages, resolve selection positions within message elements, handle separate pause reasons, update completion from the current input, filter settings across pages and expose moderation actions from a user popup. Reference B also distinguishes Kick moderation from Twitch moderation. Crust keeps its current read-only Kick capability visible in the composer.

These findings came from the pinned source. Neither checkout had a runnable desktop build available. The preview uses Crust’s own interface, assets and local chat fixtures.

## Toolkit decision

The native [egui slice](../crates/ui/examples/desktop_slice.rs) and the [browser slice](../crates/ui/examples/web_slice.html) each start with 2,000 rows, append ten per second, draw inline emote markers, complete `:Stu` with Tab and open a separate window with its own multiline editor. They use local fixtures. The browser slice uses Web APIs and the native slice uses egui viewports.

The browser trial preserved its paused scroll position and the second window’s draft. Edge reached document load in 211 ms. Keyboard injection through the next animation frame had a median of 33.37 ms including the driver. The native example created a Windows HWND in roughly 0.36–0.46 s. On Linux, the same example opened two native windows and retained a two-line draft with Tab completion, verified by copying it back from the editor. Document load and HWND creation measure different events. The prototypes do not establish a cross-toolkit latency ranking.

Edge also completed a multiline Arabic, Japanese and emoji draft at 1×, 1.25× and 2× device scale. Each run kept an independent child draft and the same 300-pixel paused offset. Median keyboard-to-animation-frame samples were 33.43, 33.52 and 34.27 ms respectively.

The preview uses egui. The existing message list virtualizes variable-height rows, native viewports already support transparent overlays and click-through, and the editor can route actions to the same draft through account switches and failed sends. The browser comparison did not qualify native overlay behavior or a Linux WebKit editing path. HTML/JS remains in the existing webview sidecar. The transport, Lua API and profile formats continue to serve the native UI.


## Screenshots

| Single channel | Alternate theme |
| --- | --- |
| [Dark workspace](images/desktop-review/dark.png) | [Light workspace](images/desktop-review/light.png) |

[First launch](images/desktop-review/launch.png) · [Split workspace](images/desktop-review/splits.png) · [Narrow detached chat](images/desktop-review/detached.png) · [Quick switch](images/desktop-review/switch.png) · [Channel tabs](images/desktop-review/tabs.png) · [Settings](images/desktop-review/settings.png) · [Linux workspace](images/desktop-review/linux.png)

[Channel search](images/desktop-review/channel-search.png) · [Cross-channel search](images/desktop-review/cross-channel-search.png)

The Windows captures use Crust’s own client window handle. The Linux capture uses the application window rectangle on a dedicated X11 display. The live traffic comes from a local IRC server. The Windows test ran with four rooms, one server tab and a copy of a previously saved test-window profile. Both the clean and populated cases launched through Crust’s normal entry point.

## Measurements

| Windows release build | Before | Preview |
| --- | ---: | ---: |
| Clean profile, first visible window | 1,638 ms | 582 ms |
| Clean profile, idle CPU / working set | 0.0% / 284.2 MiB | 0.0% / 276.6 MiB |
| Four local rooms, first visible window | 2,640 ms | 549 ms |
| Four rooms, CPU / working set | 4.7% / 310.1 MiB | 0.0% / 297.3 MiB |

These are single launches per case. Each used a fresh profile name, the same traffic source and the same 1,120 × 700 window size. CPU covers three seconds after startup and counts 100% as one core. Build jobs were running on the machine. The figures establish what happened during those runs. A release performance claim would need repeated cold and warm samples.

| Four panes × 5,000 messages, Windows | Before median / p95 | Preview median / p95 |
| --- | ---: | ---: |
| Warm rows | 2.509 / 3.436 ms | 2.486 / 4.068 ms |
| Appending at live edge | 3.058 / 4.169 ms | 2.976 / 4.272 ms |
| Appending while paused | 3.920 / 4.689 ms | 3.947 / 5.486 ms |

Each state ran for 120 frames. The denser layout drew 116 rows across four panes at the live edge, up from 96. Its higher p95 frame times are worth watching on a busy moderation desk. These figures time transcript rendering in the benchmark harness. They exclude display scanout.

Under Linux X11 with software rendering, seven keystrokes in a populated IRC room took a median **77.66 ms before** and **43.45 ms in the preview**, from injecting the key until the first changed pixels in the editor. The measurement includes the input driver, X11 capture and scheduling. A clipboard read verified the seven characters in order. First-window times in the same two runs were 1,515 and 1,012 ms. Windows input injection through UI Automation did not produce readable per-keystroke receipts.

The Windows animated-image test decoded a cold 112 × 112 GIF with 120 frames. Across seven runs, median time in the first loader call was 0.090 ms and median time to a completed decode was 35.40 ms. This measures decoder work. The four-pane run below measures rendering under traffic.

| Animated emote in every row, Linux | Before median / p95 | Preview median / p95 |
| --- | ---: | ---: |
| Warm | 1.728 / 3.515 ms | 1.377 / 2.532 ms |
| Live append | 2.051 / 4.874 ms | 1.724 / 3.175 ms |
| Paused append | 2.508 / 5.066 ms | 2.688 / 5.979 ms |

Each of the four panes retained 5,000 messages with an inline animated GIF. The test uses the real image cache and message-list renderer. The shared two-frame image measures repeated inline rendering. Different large animations have separate decode and memory costs. To reproduce this workload, set `CRUST_BENCH_ANIMATED=1` and run `cargo test -p crust-ui --release --locked perf_four_channel_backlog -- --ignored --nocapture`.

## Channel navigation and transcript performance

Clicking a result name previously left Quick Switch open in both Windows and Linux. The whole row now opens its destination. The sidebar and tab strip share a leading column for the channel mark and reserve the far edge for controls. Windows pointer checks switched rooms from both layouts. On Linux X11, three clicks across the result row opened paperclub, workshop and afterhours.

These comparisons use the previous local preview as the baseline. Each Windows renderer workload has four panes with 5,000 retained messages per pane. Live workloads replace ten messages per pane each frame. In the paused case one pane stays on older messages while the other three follow chat. Values are the median of five runs of 120 frames each, alternating which build runs first. Times cover CPU layout and painting commands.

| Message input | Workload | Previous median / p95 | Updated median / p95 |
| --- | --- | ---: | ---: |
| Tokenized chat | Warm | 3.36 / 5.73 ms | 1.51 / 2.90 ms |
| Tokenized chat | Live append | 3.90 / 6.07 ms | 1.78 / 3.51 ms |
| Tokenized chat | Paused append | 4.81 / 7.37 ms | 1.90 / 4.14 ms |
| Tokenized chat with GIF | Warm | 2.52 / 4.80 ms | 1.43 / 2.89 ms |
| Tokenized chat with GIF | Live append | 2.93 / 5.00 ms | 1.90 / 3.32 ms |
| Tokenized chat with GIF | Paused append | 3.13 / 5.75 ms | 2.23 / 3.46 ms |
| Single text span | Warm | 1.48 / 3.07 ms | 1.47 / 2.77 ms |
| Single text span | Live append | 1.79 / 3.35 ms | 1.79 / 3.27 ms |
| Single text span | Paused append | 2.10 / 4.12 ms | 1.85 / 3.73 ms |
| Single text span with GIF | Warm | 1.30 / 2.77 ms | 1.75 / 2.72 ms |
| Single text span with GIF | Live append | 1.55 / 3.12 ms | 1.52 / 3.16 ms |
| Single text span with GIF | Paused append | 1.86 / 3.57 ms | 1.89 / 3.30 ms |

The warm single-span GIF case had a higher median in the updated build. A separate seven-run check on one CPU core also had a higher median (1.62 to 2.63 ms), with a lower p95 (3.52 to 3.23 ms). The cause remains open.

The tokenized workload passes each message through the chat tokenizer. The single-span workload measures messages supplied in one piece. Set `CRUST_BENCH_TOKENIZED=1` for the tokenizer and `CRUST_BENCH_ANIMATED=1` for an inline animated GIF. Run `cargo test -p crust-ui --release --locked perf_four_channel_backlog -- --ignored --nocapture`.

| Desktop measurement | Previous preview | Updated preview |
| --- | ---: | ---: |
| First visible Windows window | 455 ms | 542 ms |
| Idle CPU | 0.0% | 0.0% |
| Idle working set | 297.2 MiB | 295.3 MiB |
| CPU while receiving chat | 1.0% | 1.6% |
| Linux key to visible change | 57.6 ms | 51.5 ms |

Windows figures are medians of three launches per build with separate, identically seeded profiles. Startup ends when Windows reports a visible window. CPU uses 100% for one core and covers four seconds at idle and three seconds under traffic. The loopback IRC server adds ten messages per second in each of four rooms. Only one room is visible.

Linux typing used X11 software rendering in WSL at the same incoming rate. Three runs per build entered sixteen characters per run. Clipboard reads verified every character in order. Pixel polling detected 48 of 48 key updates in the previous preview and 48 of 48 in the updated one. This timing includes input injection and window capture. The Windows accessibility and input-injection probes did not yield a reliable typing measurement.

## Desktop checks

- **Windows display restore.** Crust moved from a 120-DPI display to a 96-DPI display at a negative desktop coordinate. After closing and reopening the test profile, each window returned to its saved rectangle on the correct monitor. Window-manager frame tests also recover an offscreen click-through overlay.
- **Linux desktop.** A WSL Ubuntu build ran on X11 with a virtual 1,280 × 900 display. The walkthrough opened the four-room IRC profile, used Ctrl+K to switch to workshop, opened pane search and settings, resized the window to 355 × 430 and closed it through the window manager. In another session, Alt+Enter retained two lines in the draft and a second IRC connection received a single joined chat message on submission.
- **Draft and account routing.** Tests cover late uploads to inactive, closed and reopened panes. Rejected sends retain a newer draft and its reply target. Separate tests cover Unicode positions, IME events, emote completion and switching accounts while work is outstanding.
- **Browser integration.** Both native sidecars loaded a local page and received its JavaScript IPC reply. Signing into a real provider and carrying out live moderator and creator actions require accounts with the corresponding permissions.
- **Accessibility.** Windows UI Automation exposed named navigation controls and the composer. Linux AT-SPI identified Crust by application name and exposed the Settings frame, selected page and workspace buttons. Orca ran through keyboard navigation and sent speech requests, including selection feedback, to a dummy speech output. In a native X11 composer, IBus Intelligent Pinyin committed 你好. A clipboard read returned the two expected characters. A physical speech-output session and a keyboard-only journey through every control still need verification.
- **Review boundary.** The builds are local. Hosted CI has no revision containing the working-tree changes. Runtime coverage also remains open for hardware-accelerated Wayland, actual OS file-picker cancellation, installing a public update, and a live provider permission change.

## Build and package checks

The Windows release workspace passed 1,646 tests and the Linux workspace passed 1,645. Each skipped 23 tests by default. The renderer timings were run separately. Both platforms passed the project’s Clippy correctness checks. Compiler and manifest warnings remain.

The Windows x64 ZIP and Debian amd64 package each contain Crust and its webview sidecar. Both artifact digests matched. The extracted Windows binaries matched the archive contents. On Linux, the unpacked Debian binaries matched the build, opened a desktop window and completed the local JavaScript smoke test.

Open **Try Crust.cmd** to run the local Windows preview with four IRC rooms.
