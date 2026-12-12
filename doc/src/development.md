# Build, test and release

## Build and test

You need a Rust toolchain, version 1.88 or later.

| Command          | What it does                                              |
|------------------|-----------------------------------------------------------|
| `make`           | Builds `target/release/mp`                                |
| `make run`       | Builds, then shows `examples/demo.md`                     |
| `make test`      | Runs the tests                                            |
| `make lint`      | Runs `cargo fmt --check` and `cargo clippy`               |
| `make lint-man`  | Checks the man page with `mandoc`                         |
| `make check`     | Runs `lint`, `lint-man` and `test`                        |
| `make man`       | Shows the man page from the source tree                   |
| `make docs`      | Builds this site into `doc/book`. Needs `mdbook` and `pandoc` |
| `make screenshots` | Makes the images in `doc/src/img`. Needs Python with Pillow |

## Where the documentation is

| File                    | Contents                                         |
|-------------------------|--------------------------------------------------|
| `doc/mp.1`              | The man page, in the `man(7)` format             |
| `doc/src/*.md`          | The pages of this site                           |
| `doc/src/man.md`        | Made from `doc/mp.1` by `make docs`. Do not edit |
| `completions/`          | The completions for bash, zsh and fish           |
| The `USAGE` text in `src/main.rs` | The output of `mp --help`              |

When you add or change an option, update `USAGE`, `doc/mp.1` and the three
completion files. A test fails if the man page or a completion file does not
have an option that `--help` lists.

## Install to a different location

The Makefile uses the GNU directory variables.

| Variable   | Default           | Contents                        |
|------------|-------------------|---------------------------------|
| `prefix`   | `/usr/local`      | The root of the installation    |
| `bindir`   | `$(prefix)/bin`   | The `mp` program                |
| `datarootdir` | `$(prefix)/share` | The man page and the completions |
| `mandir`   | `$(datarootdir)/man` | The man page                 |
| `DESTDIR`  | empty             | A staging directory for packaging |

For example, a packager can run:

```sh
make
make install DESTDIR="$pkgdir" prefix=/usr
```

Set `TARGET` to build for a different platform, for example
`make TARGET=x86_64-unknown-linux-musl` for a static Linux binary.

## Continuous integration

Three GitHub Actions workflows are in `.github/workflows`:

| Workflow      | When it runs                  | What it does                          |
|---------------|-------------------------------|---------------------------------------|
| `ci.yml`      | Each push to `main` and each pull request | Lint, tests on Linux and macOS, and a build with the minimum Rust version |
| `docs.yml`    | A push to `main` that changes `doc/` | Builds this site and publishes it to GitHub Pages |
| `release.yml` | A push of a version tag       | Builds the packages and publishes a GitHub release |

## Make a release

1. Change the version in `Cargo.toml`.
2. Run `cargo build` to update `Cargo.lock`.
3. Change the version and the date in the `.TH` line of `doc/mp.1`.
4. Add the changes to `CHANGELOG.md`.
5. Run `make check`.
6. Commit the changes and push them to `main`.
7. Make a tag with the same version and push it.

   ```sh
   git tag v0.2.0
   git push origin v0.2.0
   ```

The release workflow stops if the tag is different from the version in
`Cargo.toml` or in `doc/mp.1`. If the build succeeds, the workflow publishes
these files:

- A `.tar.gz` file for Linux (x86-64 and ARM64) and for macOS (Apple silicon
  and Intel)
- A `.deb` and an `.rpm` package for Linux (x86-64 and ARM64)
- `SHA256SUMS`

To build the packages without a release, start the workflow manually from the
Actions tab. The packages are then artifacts of the workflow run.
