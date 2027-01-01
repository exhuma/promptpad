# promptpad

promptpad is a small desktop application to collect prompts for coding agents.

While an agent is working, you usually already know what you want to ask next.
promptpad gives you a place to write that down, without leaving what you are
doing. When the agent is ready, you copy the prompt over. Think of it as a
"better Notepad". It is not a task manager.

![The main window with buckets on the left and prompts on the right][main]

- `Ctrl+Shift+Space` opens a small capture window from any application.
- Prompts are grouped in "buckets", for example one per project.
- Everything works with the keyboard alone.
- The data is stored in plain files on your computer. There is no server.

The project is still young. I use it on Linux. The Windows and macOS versions
are built automatically, but have not been tested by hand.

## Installing

Installers for Linux, Windows and macOS are on the [releases page][releases].
The [user guide][guide] explains which file to take, how to use the
application, and what doesn't work yet.

## Development

[SETUP.md][setup] lists the system packages which you need on Linux. Once they
are installed, run the following:

```sh
task develop                   # check the setup, install the dependencies
npm run tauri dev              # run the application
task build                     # make a local release build
cargo test -p promptpad-core   # run the tests of the storage engine
```

The storage engine in `crates/promptpad-core` does not depend on Tauri. This
makes it possible to test it without the GUI libraries. The user interface has
no automated tests. [AGENTS.md][agents] describes the layout of the repository
and the decisions behind it.

Wayland desktops find the icon of a window through an installed menu entry. To
see it with a local release build (`task build`), run
`task desktop:install`. Run `task desktop:remove` before you install the `.deb`,
because the local entry would hide the one from the package.

## Releasing

Pushing a version tag starts `.github/workflows/release.yml`. It builds the
installers and publishes them on GitHub. The version is the date of the
release:

```
vYYYY.M.D            # stable, becomes the "Latest release" on GitHub
vYYYY.M.D-alpha.N    # pre-release, "beta" and "rc" work as well
```

Each pull request with a change users notice adds a row to `changelog.in`,
with the version `unreleased`. To make a release, set the version, replace
`unreleased` with it, render `CHANGELOG.md`, commit, then push the tag:

```sh
task version:bump VERSION=2026.9.29-alpha.1
sed -i 's/^unreleased /2026.9.29a1 /' changelog.in
uvx clproc changelog.in render -f md -o CHANGELOG.md
git commit -am "Release 2026.9.29-alpha.1"
git tag v2026.9.29-alpha.1
git push origin main v2026.9.29-alpha.1
```

`changelog.in` uses the Python form of the version: `-alpha.1` becomes `a1`,
`-beta.1` becomes `b1` and `-rc.1` becomes `rc1`. The workflow stops if the
changelog has no entry for the tag, and puts that release's entries on the
GitHub release page. Never edit `CHANGELOG.md` by hand.

The version is stored in `package.json`, `src-tauri/Cargo.toml` and
`src-tauri/tauri.conf.json`. The workflow stops before building if one of them
differs from the tag. `crates/promptpad-core` keeps its own version, because it
is only used internally.

The scripts behind this are in `scripts/`. Run `scripts/test_release_scripts.sh`
after changing one of them.

### Why Is the Windows Version Different?

An `.msi` file only accepts versions up to `255.255.65535`, so a year does not
fit. For this reason, `scripts/windows_msi_version.sh` shortens the version
for the Windows build only. For example, `2026.9.29-alpha.2` becomes
`26.9.29102`. The last number is the day, followed by one digit for the channel
and two for the pre-release number.

## License

promptpad is available under the [MIT License][license].

[main]: docs/images/main-window.png
[releases]: https://github.com/exhuma/promptpad/releases
[guide]: docs/user-guide.md
[setup]: SETUP.md
[agents]: AGENTS.md
[license]: LICENSE
