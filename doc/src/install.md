# Install mp

Packages for Linux and macOS are on the
[releases page](https://github.com/gridcell/mp/releases/latest). Each package
has the `mp` program, the man page and the shell completions.

In the commands on this page, replace `0.1.0` with the version that you
downloaded.

| System                               | File                                         |
|--------------------------------------|----------------------------------------------|
| Debian, Ubuntu (x86-64)              | `mp_0.1.0-1_amd64.deb`                       |
| Debian, Ubuntu (ARM64)               | `mp_0.1.0-1_arm64.deb`                       |
| Fedora, RHEL, openSUSE (x86-64)      | `mp-0.1.0-1.x86_64.rpm`                      |
| Fedora, RHEL, openSUSE (ARM64)       | `mp-0.1.0-1.aarch64.rpm`                     |
| Other Linux (x86-64)                 | `mp-0.1.0-x86_64-unknown-linux-musl.tar.gz`  |
| Other Linux (ARM64)                  | `mp-0.1.0-aarch64-unknown-linux-musl.tar.gz` |
| macOS (Apple silicon)                | `mp-0.1.0-aarch64-apple-darwin.tar.gz`       |
| macOS (Intel)                        | `mp-0.1.0-x86_64-apple-darwin.tar.gz`        |

The Linux binaries are static. They do not need a specific version of the C
library.

## Debian and Ubuntu

```sh
sudo apt install ./mp_0.1.0-1_amd64.deb
```

To remove `mp`, run `sudo apt remove mp`.

## Fedora, RHEL and openSUSE

```sh
sudo dnf install ./mp-0.1.0-1.x86_64.rpm
```

On openSUSE, use `sudo zypper install --allow-unsigned-rpm` with the same file.
The packages are not signed, so `dnf` and `zypper` tell you that they did not
check a signature. To remove `mp`, run `sudo dnf remove mp`.

## Other Linux distributions, and macOS

1. Extract the tarball for your system.

   ```sh
   tar -xzf mp-0.1.0-x86_64-unknown-linux-musl.tar.gz
   cd mp-0.1.0-x86_64-unknown-linux-musl
   ```

2. Copy the program to a directory in your `PATH`.

   ```sh
   sudo install -m 755 mp /usr/local/bin/mp
   ```

3. Copy the man page.

   ```sh
   sudo install -d /usr/local/share/man/man1
   sudo install -m 644 mp.1 /usr/local/share/man/man1/mp.1
   ```

4. Optional: [install the shell completions](#install-the-shell-completions)
   from the `completions` directory.

On macOS, if you downloaded the tarball with a browser, macOS can refuse to
run the program because it is not signed. If that occurs, remove the
quarantine attribute:

```sh
xattr -d com.apple.quarantine /usr/local/bin/mp
```

## Check the download

Each release has a `SHA256SUMS` file. To check the files that you downloaded,
put `SHA256SUMS` in the same directory and run:

```sh
sha256sum --check --ignore-missing SHA256SUMS
```

On macOS, use `shasum -a 256 --check --ignore-missing SHA256SUMS`.

Each release also has a build attestation. If you have the GitHub CLI, you can
confirm that the release workflow of this repository built a file:

```sh
gh attestation verify mp_0.1.0-1_amd64.deb --repo gridcell/mp
```

## Build from source

You need a Rust toolchain (`cargo`, version 1.88 or later) and `make`.

```sh
git clone https://github.com/gridcell/mp.git
cd mp
make
sudo make install
```

`make install` installs to `/usr/local`. To install for your user only, set
`prefix`. No `sudo` is necessary.

```sh
make install prefix=$HOME/.local
```

To remove `mp`, run `make uninstall` with the same `prefix`.

## Install the shell completions

The `.deb` and `.rpm` packages and `make install` install the completions for
bash, zsh and fish. If you installed from a tarball, copy the file for your
shell:

| Shell | File                  | Copy it to                                       |
|-------|-----------------------|--------------------------------------------------|
| bash  | `completions/mp.bash` | `~/.local/share/bash-completion/completions/mp`  |
| zsh   | `completions/_mp`     | a directory in your `fpath`                      |
| fish  | `completions/mp.fish` | `~/.config/fish/completions/mp.fish`             |

The bash location needs the `bash-completion` package. Without that package,
add `source /path/to/mp.bash` to your `~/.bashrc`.

For zsh, the directory must be in `fpath` before `compinit` runs. For example,
in `~/.zshrc`:

```sh
fpath=(~/.zsh/completions $fpath)
autoload -Uz compinit && compinit
```

If you ran `make install prefix=$HOME/.local`, zsh does not look in
`~/.local/share/zsh/site-functions`. Add that directory to `fpath` in the same
way.

## Make sure that it works

```sh
mp --version
man mp
```
