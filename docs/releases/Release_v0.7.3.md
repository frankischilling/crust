# Crust v0.7.3

This release updates the desktop workspace, moves search into floating bars,
and reduces the work needed to render busy chats.

## Navigation and search

- The sidebar and tab strip align channel names, unread counts, and close
  controls. Click anywhere on a Quick Switch result to open it.
- Ctrl+F searches the active channel. Ctrl+Shift+F searches across channels.
  Both bars open inside Crust, and reopening search restores the query.
- The channel search bar floats over the transcript and leaves chat visible
  around it. Open **Filters** to search by sender or regular expression.

## Chat and performance

- Each composer shows where its message will go. Split panes and detached
  chats keep their own drafts and searches.
- Consecutive words render as a single selectable run. Paused panes reuse
  their message index as new messages arrive.
- In the four-pane text benchmark, median transcript render time fell from
  3.90 to 1.78 ms during live traffic and from 4.81 to 1.90 ms with one pane
  paused. The [desktop review](../DESKTOP_REVIEW.md) includes the measurements
  that slowed down and screenshots of the new workspace.

Windows x64 and Debian amd64 downloads include SHA-256 checksums.
