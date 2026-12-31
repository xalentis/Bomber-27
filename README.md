# Bomber 27

A top-down World War 2 bombing game written in Rust with
[macroquad](https://github.com/not-fl3/macroquad). Take off from the home
airstrip, follow the compass to the target, and wreck it with five bombs while
fighters and flak try to stop you. The whole country turns beneath you as you
fly. One binary, no asset downloads: all the scenery, aircraft, music and sound
effects are generated in code when the game starts.

![Title screen](screenshots/title.png)

## Campaigns

Winning a campaign opens the next one. A flight lasts ten minutes at most.

| | |
| --- | --- |
| **1. The Iron Road**<br>The goods yard at Varnholt Junction, by day.<br><br>![The goods yard](screenshots/iron_road.png) | **2. Night Express**<br>An armoured train on the Osterling line, by night. It is moving, it shoots back, and it is heading for the safety of a tunnel.<br><br>![The armoured train](screenshots/night_express.png) |
| **3. Smokestacks**<br>The Krellheim engine works, at dusk, hidden under a smoke screen.<br><br>![The engine works](screenshots/smokestacks.png) | **4. High Water**<br>The Eisental dam, on a snowy morning, with gunboats on the lake and a crosswind in the valley.<br><br>![The dam](screenshots/high_water.png) |

All places and enemy aircraft are fictional.

## Install and build

There are no ready-made downloads, so you build the game yourself. You need
[Rust](https://rustup.rs) and a C toolchain. The game is developed and tested
on Linux. Windows and macOS are supported by the libraries it uses, but have not
been tested yet; please open an issue if something does not work.

### 1. Install the tools

**Linux**

1. Install a compiler and the sound library.

   Debian, Ubuntu, Mint:

   ```sh
   sudo apt install build-essential git curl libasound2-dev
   ```

   Fedora:

   ```sh
   sudo dnf install gcc git curl alsa-lib-devel
   ```

   Arch:

   ```sh
   sudo pacman -S --needed base-devel git curl alsa-lib
   ```

   A normal desktop already has the rest: OpenGL, X11 (or XWayland), libXi and
   libxkbcommon.
2. Install Rust, accept the defaults, then open a new terminal:

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

**Windows**

1. Install [Git](https://git-scm.com/download/win).
2. Install the
   [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/)
   and tick "Desktop development with C++".
3. Download and run `rustup-init.exe` from <https://rustup.rs>, accept the
   defaults, then open a new terminal.

**macOS**

1. Install the command-line tools, which include Git:

   ```sh
   xcode-select --install
   ```
2. Install Rust, accept the defaults, then open a new terminal:

   ```sh
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

Check it worked with `cargo --version`. If you already had Rust, run
`rustup update` first; the game is built with Rust 1.95.

### 2. Build and play

The same on every system:

```sh
git clone <this repository's address>
cd <the folder it made>
cargo run --release
```

The first build downloads the libraries, so it needs an internet connection and
takes longer than later ones. Keep `--release`: without it the game runs
noticeably slower.

The finished program is `target/release/bomber27`, or
`target\release\bomber27.exe` on Windows. You can copy that one file anywhere
and run it on its own.

### If something goes wrong

- **Linux, "unable to find library -lasound":** install the sound library from
  step 1.
- **Windows, "linker `link.exe` not found":** the Build Tools are missing, or
  "Desktop development with C++" was not ticked.
- **macOS, "linker `cc` not found" or "invalid active developer path":** run
  `xcode-select --install`.
- **No sound:** press M in case the game is muted, then check the system's
  output device.

## Controls

| Key | Action |
| --- | --- |
| Up / Down | airspeed; Up also starts the take-off |
| Left / Right | turn, tighter with each tap |
| Space | front guns (hold) |
| R | tail turret (hold) |
| B | drop a bomb |
| P | pause |
| M | mute |
| Esc | back to the menu |
| Up / Down, Enter (title screen) | choose a campaign, take off |

Speed and turns hold when you let go of the key. To level out of a turn, tap the
other way.

## How to play

- **Finding the target:** the red arrow on the compass points to it, and the bar
  at the top left shows how far there is to go.
- **Bombing:** a bomb lands where the ring ahead of the nose is. Turn round for
  as many passes as you need.
- **Guns:** both guns aim themselves; you decide when to fire. The front guns
  cover what is ahead and on the ground, the turret covers your tail.
- **Ending a flight:** wreck enough of the target to win. You lose if you are
  shot down, run out of fuel or bombs, or let the train escape.

### On the way

- **Ground targets:** convoys, trains, barges, fuel dumps and airstrips can be
  strafed or bombed. Finish off a whole group and a crate drops ahead of you.
- **Crates:** fly through them for repairs (green), bullets (yellow), fuel (red)
  or an extra bomb (blue).
- **Fighters** come in waves. The red-nosed ace runs when hurt and comes back
  for the final battle.
- **Friendly fighters** sometimes join you for a while.
- **Flak** reaches only as far as the red ring round each gun.
- **Storm clouds** hide you from fighters and flak, but throw you about.
- **Balloons** block the way. Shoot them or fly between them.

### Hints for each target

<details>
<summary><strong>The goods yard</strong></summary>

- Spread your hits across the yard. Bombing the same spot twice is wasted.
</details>

<details>
<summary><strong>The armoured train</strong></summary>

- Drop just ahead of the car you want.
- The shell cars (yellow bands) and the fuel car (silver) take their neighbours
  with them.
- Wrecking the engine stops the train, so it can no longer escape.
</details>

<details>
<summary><strong>The engine works</strong></summary>

- Shoot up the smoke pots round the edge to clear the smoke.
- The big halls take two bombs each. One between them damages both.
- Aircraft you leave on the airstrip on the way take off after you.
</details>

<details>
<summary><strong>The dam</strong></summary>

- Aim for the wall, and for the middle of it, where it is weakest.
- The blowing snow shows which way the wind pushes you. The bombsight already
  allows for it.
</details>

## Saved progress

The game remembers which campaigns you have won in one small file. Delete it to
start again.

| System | File |
| --- | --- |
| Linux, macOS | `~/.local/share/bomber27/progress` |
| Windows | `%APPDATA%\bomber27\progress` |

## For developers

`cargo test --release` checks the rules, and has a computer pilot fly 480
missions to check the balance of each campaign.

```sh
# Let the computer fly campaign 2, starting 140 seconds in.
cargo run --release -- --page 7 --campaign 2 --auto --skip 140
# Save a picture after 60 frames, then quit.
cargo run --release -- --page 7 --campaign 4 --auto --skip 160 --frames 60 --shot shot.png
```

| File | What it does |
| --- | --- |
| `src/level.rs` | what is on the map in each campaign |
| `src/game.rs` | the rules: flying, fighting, bombs, winning and losing |
| `src/world.rs` | the landscape, painted in tiles as you fly |
| `src/build.rs` | buildings, targets, vehicles and boats |
| `src/aircraft.rs` | the aircraft |
| `src/fx.rs` | explosions, smoke, flak, clouds and lights |
| `src/audio.rs` | sound effects and the title music |
| `src/ui.rs` | the title lettering, compass and gauges |
| `src/main.rs` | the window, the title screen and drawing a flight |
| `src/save.rs` | saved progress |

## Licence and credits

© Gideon Vos 2026. The game is shared under the [MIT Licence](LICENSE).

Text is set in the Ubuntu font family. The fonts are copyright Canonical Ltd and are
shared under the [Ubuntu Font Licence](assets/fonts/LICENCE.txt).
