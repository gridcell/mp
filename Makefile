# mp — Markdown preview for the terminal.
#
#   make                           build a release binary
#   make check                     run the linters and the tests
#   sudo make install              install to /usr/local
#   make install prefix=~/.local   install for your user only
#   make uninstall                 remove (use the same prefix)
#
# The directory variables follow the GNU conventions: prefix, bindir,
# datarootdir and mandir. PREFIX is accepted as another name for prefix.
# DESTDIR is honoured for staged installs (packaging).

PREFIX      ?= /usr/local
prefix      ?= $(PREFIX)
exec_prefix ?= $(prefix)
bindir      ?= $(exec_prefix)/bin
datarootdir ?= $(prefix)/share
mandir      ?= $(datarootdir)/man
man1dir     ?= $(mandir)/man1
bashcompdir ?= $(datarootdir)/bash-completion/completions
zshcompdir  ?= $(datarootdir)/zsh/site-functions
fishcompdir ?= $(datarootdir)/fish/vendor_completions.d

CARGO           ?= cargo
INSTALL         ?= install
INSTALL_PROGRAM ?= $(INSTALL) -m 755
INSTALL_DATA    ?= $(INSTALL) -m 644
MDBOOK          ?= mdbook
PANDOC          ?= pandoc

# Set TARGET to build for another platform, for example
# TARGET=x86_64-unknown-linux-musl for a static Linux binary.
TARGET ?=
ifeq ($(TARGET),)
BIN := target/release/mp
else
BIN := target/$(TARGET)/release/mp
CARGO_TARGET := --target $(TARGET)
endif

SRC := Cargo.toml Cargo.lock $(wildcard src/*.rs)

.PHONY: all build debug test check lint lint-man fmt run man \
	install uninstall docs screenshots clean

all: build

build: $(BIN)

$(BIN): $(SRC)
	$(CARGO) build --release --locked $(CARGO_TARGET)

debug:
	$(CARGO) build

test:
	$(CARGO) test --locked

lint:
	$(CARGO) fmt --check
	$(CARGO) clippy --locked --all-targets -- -D warnings

# Needs mandoc. groff finds fewer problems, so it is only the fallback.
lint-man:
	@if command -v mandoc >/dev/null 2>&1; then \
		mandoc -T lint -W warning doc/mp.1; \
	else \
		groff -man -ww -z doc/mp.1; \
	fi

fmt:
	$(CARGO) fmt

check: lint lint-man test

run: build
	$(BIN) examples/demo.md

# Read the man page without installing it.
man:
	man -l doc/mp.1

install: $(BIN)
	$(INSTALL) -d $(DESTDIR)$(bindir) $(DESTDIR)$(man1dir) \
		$(DESTDIR)$(bashcompdir) $(DESTDIR)$(zshcompdir) $(DESTDIR)$(fishcompdir)
	$(INSTALL_PROGRAM) $(BIN) $(DESTDIR)$(bindir)/mp
	$(INSTALL_DATA) doc/mp.1 $(DESTDIR)$(man1dir)/mp.1
	$(INSTALL_DATA) completions/mp.bash $(DESTDIR)$(bashcompdir)/mp
	$(INSTALL_DATA) completions/_mp $(DESTDIR)$(zshcompdir)/_mp
	$(INSTALL_DATA) completions/mp.fish $(DESTDIR)$(fishcompdir)/mp.fish

uninstall:
	rm -f $(DESTDIR)$(bindir)/mp \
		$(DESTDIR)$(man1dir)/mp.1 \
		$(DESTDIR)$(bashcompdir)/mp \
		$(DESTDIR)$(zshcompdir)/_mp \
		$(DESTDIR)$(fishcompdir)/mp.fish

# The documentation site. Needs mdbook and pandoc. The output is in doc/book.
docs: doc/src/man.md
	$(MDBOOK) build doc

# The man page as a page of the site. doc/mp.1 is the source.
doc/src/man.md: doc/mp.1
	{ printf '# Man page\n\nThis page is the manual page `mp(1)`. '; \
	  printf 'After you install `mp`, read it with `man mp`.\n\n'; \
	  $(PANDOC) -f man -t gfm --shift-heading-level-by=1 doc/mp.1; } > $@

# The screenshots in the README and on the site. Needs Python with Pillow
# and the DejaVu Sans Mono fonts.
screenshots: $(BIN)
	scripts/screenshots.sh $(BIN)

clean:
	$(CARGO) clean
	rm -rf doc/book doc/src/man.md
