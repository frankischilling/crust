"""Open Crust with a separate profile and a few rooms on a loopback IRC server."""
import argparse
import asyncio
import json
import os
from pathlib import Path
import sys

PORT = 39684 if os.name == "nt" else 39682
ROOMS = ("printroom", "workshop", "afterhours", "paperclub")
LINES = (
    ("Mira", "The new proofs are here. I’ll hold the indigo one up to the camera."),
    ("Nell", "Which paper is that? The back looks almost blue."),
    ("otto", "Warm white, 120 gsm. It picks up the colour from the print above it."),
    ("Juno", "I like the registration marks in the margin."),
    ("Sol", "Me too. Leave them in for this run?"),
    ("Lin", "The second colour moved a little on the left side."),
    ("Mira", "Good catch. I’ll adjust the guide before the next sheet."),
    ("paperplane", "Just joined. Are we looking at the first proof or the second?"),
    ("Nell", "Second proof. The first is drying next to the press."),
    ("Noor", "The small lettering is much easier to read on this one."),
    ("Mira", "I’ll put both sheets side by side after the break."),
)

async def room_connection(reader, writer, clients=None):
    rooms = {}
    if clients is None:
        clients = {}
    clients[writer] = rooms
    nick = "Reader"

    def send(line):
        writer.write((line + "\r\n").encode())

    async def traffic():
        while True:
            await asyncio.sleep(4)
            for room, count in list(rooms.items()):
                sender, body = LINES[count % len(LINES)]
                send(f":{sender}!studio@localhost PRIVMSG {room} :{body}")
                rooms[room] += 1
            await writer.drain()

    incoming = asyncio.create_task(traffic())
    try:
        while line := await reader.readline():
            words = line.decode(errors="replace").strip().split()
            if not words:
                continue
            command = words[0]
            if command == "NICK" and len(words) > 1:
                nick = words[1]
            elif command == "USER":
                send(f":studio 001 {nick} :Welcome to the preview")
            elif command == "PING" and len(words) > 1:
                send(f"PONG {words[1]}")
            elif command == "JOIN" and len(words) > 1:
                room = words[1]
                send(f":{nick}!reader@localhost JOIN :{room}")
                for index in range(36):
                    sender, body = LINES[(index + len(rooms)) % len(LINES)]
                    send(f":{sender}!studio@localhost PRIVMSG {room} :{body}")
                rooms[room] = 36
            elif command == "PRIVMSG" and len(words) > 2 and words[1] in rooms:
                body = line.decode(errors="replace").rstrip("\r\n").partition(" :")[2]
                if body:
                    message = f":{nick}!reader@localhost PRIVMSG {words[1]} :{body}\r\n".encode()
                    for peer, joined in list(clients.items()):
                        if peer is not writer and words[1] in joined and not peer.is_closing():
                            peer.write(message)
            elif command == "PART" and len(words) > 1:
                rooms.pop(words[1], None)
            await writer.drain()
    except ConnectionError:
        pass
    finally:
        clients.pop(writer, None)
        incoming.cancel()
        await asyncio.gather(incoming, return_exceptions=True)
        writer.close()

def prepare_profile():
    name = "desktop-preview"
    if sys.platform == "win32":
        config = Path(os.environ["APPDATA"]) / "crust" / f"crust-{name}" / "config"
    elif sys.platform.startswith("linux"):
        config = Path(os.environ.get("XDG_CONFIG_HOME") or Path.home() / ".config") / f"crust-{name}"
    else:
        raise SystemExit("This preview runs on Windows and Linux.")
    config.mkdir(parents=True, exist_ok=True)
    try:
        with (config / "settings.toml").open("x", encoding="utf8") as settings:
            joins = [f"irc://127.0.0.1:{PORT}/{room}" for room in ROOMS]
            settings.write('enable_irc_beta = true\nirc_nick = "Reader"\n')
            settings.write(f"auto_join = {json.dumps(joins)}\n")
            settings.write(f'last_active_channel = "irc:0:127.0.0.1:{PORT}:printroom"\n')
    except FileExistsError:
        pass
    return dict(os.environ, CRUST_PROFILE=name)

async def show_running_windows_preview(root):
    script = r"""
        $root = (Get-Location).Path + '\'
        foreach ($app in Get-CimInstance Win32_Process -Filter "Name = 'crust.exe'") {
            if (!$app.ExecutablePath -or !$app.ExecutablePath.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) {
                continue
            }
            $parent = Get-CimInstance Win32_Process -Filter ("ProcessId = " + $app.ParentProcessId)
            if ($parent.CommandLine -match 'preview_desktop\.py') {
                $shell = New-Object -ComObject WScript.Shell
                if ($shell.AppActivate([int]$app.ProcessId)) { exit 0 }
            }
        }
        exit 1
    """
    process = await asyncio.create_subprocess_exec(
        "powershell.exe", "-NoProfile", "-Command", script,
        cwd=root, stdout=asyncio.subprocess.DEVNULL, stderr=asyncio.subprocess.DEVNULL,
    )
    return await process.wait() == 0


async def main():
    parser = argparse.ArgumentParser(description=__doc__)
    root = Path(__file__).resolve().parents[1]
    default = root / "target" / "release" / ("crust.exe" if os.name == "nt" else "crust")
    if os.name == "nt":
        builds = [path for path in [default, *(root / "dist" / "windows").glob("crust-*-windows-x64/crust.exe")] if path.is_file()]
        if builds:
            default = max(builds, key=lambda path: path.stat().st_mtime_ns)
    parser.add_argument("--app", type=Path, default=default)
    exe = parser.parse_args().app.resolve()
    if not exe.is_file():
        raise SystemExit(f"Build the Crust release binary first. Expected {exe}")
    try:
        clients = {}
        server = await asyncio.start_server(
            lambda reader, writer: room_connection(reader, writer, clients), "127.0.0.1", PORT
        )
    except OSError as error:
        if os.name == "nt" and await show_running_windows_preview(root):
            return 0
        raise SystemExit(f"Could not open the local preview on port {PORT}. {error}") from error
    async with server:
        app = await asyncio.create_subprocess_exec(str(exe), cwd=exe.parent, env=prepare_profile())
        try:
            return await app.wait()
        finally:
            for writer in list(clients):
                writer.close()

if __name__ == "__main__":
    sys.exit(asyncio.run(main()))
