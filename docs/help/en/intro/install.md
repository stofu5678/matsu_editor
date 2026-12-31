<!-- ja: 188261420afc2692 -->
# Installing and Starting

The packages of MATSU Editor are in the releases on GitHub (<https://github.com/stofu5678/matsu_editor/releases>). They are not signed yet, so the OS may show a warning when you open one for the first time.

In the file names, `<version>` stands for the version number (such as `v0.9.2`). There is also a release named `nightly`, which has the latest work in progress.

## Windows

Use one of the following. `<target>` is `windows-x64` on an x64 PC and `windows-arm64` on an ARM64 PC.

| File | Description |
|---|---|
| `matsu-<version>-<target>-setup.exe` | Installer |
| `matsu-<version>-<target>.zip` | A complete set that only needs to be extracted |

### Using the installer

1. Run `matsu-<version>-<target>-setup.exe`
2. Follow the instructions on the screen. The language of the installer follows the display language of Windows: Japanese if Windows is in Japanese, and English otherwise

The installer works as follows.

- By default, it installs MATSU Editor only for you (`%LOCALAPPDATA%\Programs\MATSU Editor`). This needs no administrator rights. If you choose to install for all users in the first dialog, it installs into `Program Files`
- It adds an entry to the Start menu and to **Apps** in the Windows settings (for uninstalling)
- Installing over an older version updates it. The x64 and ARM64 versions are treated as the same product
- There are options to choose from

| Item | Name | Default | Description |
|---|---|---|---|
| Open with | `openwith` | On | Shows `matsu.exe` in the "Open with" list |
| Association of `.txt` | `associatetxt` | Off | Registers MATSU Editor as a program that opens `.txt` and shows it in "Default apps". You decide the default app. The installer does not take it over |
| Add to PATH | `addtopath` | Off | Adds the installation folder to the PATH. Uninstalling removes it |

- The installer does not touch your data. Installing, updating and uninstalling do not create, change or delete `matsu.ini` or anything else in the settings folder (`%APPDATA%\matsu-editor`). There is no option to delete the settings either
- Uninstalling deletes the files that the installer put there. It also removes the associations that MATSU Editor made through the check boxes of the [File Type List](../type-settings-window/type-list.md) (the "MATSU Editor" entry of the right-click menu and the choice of the default app), but only for the user who uninstalls. If there was a default before, it is restored. Anything that MATSU Editor did not make is left alone. The associations of other users of the same PC remain, so those users should turn off the check boxes before MATSU Editor is uninstalled
  - Internally, the uninstaller removes them by calling `matsu.exe` with an internal argument before it deletes the program. This argument is not meant for users. If the removal fails, uninstalling still continues

You can also run the installer from the command line.

```text
matsu-<version>-<target>-setup.exe /VERYSILENT /SUPPRESSMSGBOXES
matsu-<version>-<target>-setup.exe /CURRENTUSER
matsu-<version>-<target>-setup.exe /ALLUSERS
matsu-<version>-<target>-setup.exe /TASKS="openwith,associatetxt,addtopath"
matsu-<version>-<target>-setup.exe /LANG=ja
```

| Option | Meaning |
|---|---|
| `/VERYSILENT /SUPPRESSMSGBOXES` | Installs without showing any screen |
| `/CURRENTUSER`, `/ALLUSERS` | Decides for whom to install |
| `/TASKS=...` | Chooses the options by name |
| `/LANG=ja`, `/LANG=en` | Decides the language of the installer |

### Using the zip

1. Extract the zip to any place you like
2. Run `matsu.exe` in it

The zip contains the program, `matsu-script.exe` (which runs macros), the license documents, the icon images and a short `README.txt`. Keep `matsu-script.exe` in the same folder as `matsu.exe`. `matsu.exe` uses the one next to itself.

Because the program is not signed, SmartScreen of Windows may show a warning.

## macOS

On macOS, only Apple silicon (ARM64) is supported. Use one of the following.

| File | Description |
|---|---|
| `matsu-<version>-macos-arm64.dmg` | Disk image |
| `matsu-<version>-macos-arm64.tar.gz` | Archive |

### Using the dmg

1. Open the `.dmg`. The volume "MATSU Editor" contains `MATSU Editor.app` and a link to "Applications"
2. Drag `MATSU Editor.app` to "Applications"
3. Open `MATSU Editor.app` in "Applications"

The `.dmg` sets nothing up and does not touch the settings folder.

`MATSU Editor.app` declares the kinds of files that it can open, so it appears under "Open With" in the Finder. The declaration does not make it the default app for anything. It becomes the default only when you press **Open on Double Click** in the [File Type List](../type-settings-window/type-list.md).

### Opening it for the first time

The app has only a simple signature and is not notarized (checked by Apple). When you open it for the first time, macOS may say that it cannot verify the developer. In that case, try to open it once, then go to "Privacy & Security" in "System Settings", choose "Open Anyway" and enter your login password. This button is shown only for about an hour after you tried to open the app.

On macOS 14 and earlier, you can also click the app while holding down the Control key and choose "Open". On macOS 15 and later, this does not work.

If macOS says that the app is damaged, the cause is the quarantine mark that the browser put on it. Remove the mark with this command in the terminal.

```sh
xattr -dr com.apple.quarantine "MATSU Editor.app"
```

### Starting from the terminal

```sh
"/Applications/MATSU Editor.app/Contents/MacOS/matsu" file.txt
```

## Linux

There are versions for x64 and ARM64. `<target>` is `linux-x64` or `linux-arm64`.

| File | Description |
|---|---|
| `matsu-<version>-<target>.deb` | Package for Debian, Ubuntu and related distributions |
| `matsu-<version>-<target>.rpm` | Package for Fedora and related distributions |
| `matsu-<version>-<target>.tar.gz` | A complete set that only needs to be extracted |

### Using a package

```sh
# Debian, Ubuntu
sudo apt install ./matsu-<version>-<target>.deb

# Fedora
sudo dnf install ./matsu-<version>-<target>.rpm
```

- The program is installed in `/usr/lib/matsu-editor/`, and `/usr/bin/matsu` is a link to it
- An entry for the list of applications (`.desktop`) is installed. Of the extensions in the file type settings, its `MimeType=` has only the standard types that shared-mime-info defines (`text/plain`, `text/x-csrc` and so on). The package does not install types that only MATSU Editor has, because MATSU Editor would then become the default for some types without your asking. It appears under "Open With" but does not take over the default app. To make it the default, use the check boxes of the [File Type List](../type-settings-window/type-list.md)
- Installing and removing the package do not touch the settings folder (`~/.config/matsu-editor`)
- The `.deb` requires glibc and other libraries of the system it was built on (Ubuntu 24.04). It cannot be installed on older distributions
- Vulkan is used for drawing

### Using the tar.gz

1. Extract it to any place you like
2. Run `matsu` in it

Keep `matsu-script` in the same folder as `matsu`.

If you want MATSU Editor to appear under "Open With", or want to use the check boxes of the File Type List, install the `.desktop` file for yourself from the extracted folder (`README.txt` explains this too).

```sh
./install-user.sh
```

It writes only to `~/.local/share/applications/` (and runs `update-desktop-database` on that folder if the command exists). The path of the extracted folder is put into `Exec=`, quoted by the rules of Desktop Entry, so it may contain spaces, `"`, `$` and `\`.

The XML file that comes with it (`io.github.stofu5678.matsu-editor.xml`) has the types that only MATSU Editor has, for extensions that shared-mime-info does not know (the packages do not install it). You do not have to install it: the check boxes of the File Type List write the types they need for you. To install it as well, run `./install-user.sh --with-mime` (it puts the file in `~/.local/share/mime/packages/` and runs `update-mime-database`).

## How to start it

You can start MATSU Editor from its icon or from the terminal.

```sh
matsu [--separate-process] [options of SAKURA Editor] [--] [path...]
```

- Without a file, one empty window opens
- With files, those files open
- `--`: everything after it is taken as a file, even a name that starts with `-`
- `--separate-process`: runs as an independent process without looking for a running MATSU Editor (for tests and development)

MATSU Editor runs as one process for each settings file (`matsu.ini`) in use. When you start `matsu` again, it hands the files to open and the working folder to the running MATSU Editor and ends at once. If a file is already open, its window comes to the front.

You can also use the command line options of SAKURA Editor. Their names are not case-sensitive. Write the value after `=` or `:`.

| Option | Meaning |
|---|---|
| `-X=` `-Y=` `-VX=` `-VY=` | Position of the cursor and of the view right after opening |
| `-CODE=` | Encoding (the number used by SAKURA Editor) |
| `-TYPE=` | Chooses the file type settings by an extension |
| `-R` | View Mode |
| `-SX=` `-SY=` `-WX=` `-WY=` | Size and position of a new window |
| `-GREPMODE` `-GREPDLG` `-GKEY=` `-GREPR=` `-GFILE=` `-GFOLDER=` `-GOPT=` `-GCODE=` | Grep |
| `-M=` | File of a macro to run after loading |
| `-PROF=` | Profile of the settings (a subfolder for the settings file). See [The Settings File matsu.ini](settings-file.md) |
| `-PROFMGR` | Opens the Profile Manager at the start so that you can choose a profile |
| `-@=` | Response file |

`-NOWIN` and `-GROUP=` are accepted but do nothing. `-DEBUGMODE` only sets the file type to `output`, unless `-TYPE=` comes before it.

`-PROFMGR` opens the Profile Manager ([The Settings File matsu.ini](settings-file.md)).

### PATH on macOS

An app started from the Finder or the Dock does not go through a shell, so its `PATH` is minimal. When MATSU Editor starts, it runs your login shell once in the background to read the `PATH`, and uses it to look for external commands and the languages of macros. If it cannot read the `PATH` within 10 seconds, it keeps the `PATH` it was started with. When you start it from the terminal, the `PATH` of the terminal is used as it is.
