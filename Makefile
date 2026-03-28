PREFIX   ?= $(HOME)/.local
BIN_DIR   = $(PREFIX)/bin
NAME      = zero_shell
CONFIG    = $(HOME)/.zeroshrc
SHELL_BIN = $(BIN_DIR)/$(NAME)

.PHONY: all build install uninstall set-default-shell test fmt check clean

all: build

build:
	@cargo build --release

test:
	@cargo test

fmt:
	@cargo fmt

check:
	@cargo clippy

install: build
	@install -d -m 755 "$(BIN_DIR)"
	@install -m 755 "target/release/$(NAME)" "$(BIN_DIR)"
	@[ -f "$(CONFIG)" ] || printf '# zero_shell config\nexport HISTFILE="$$HOME/.zsh_history"\nexport HISTSIZE=1000\n' > "$(CONFIG)"
	@for rc in "$(HOME)/.bashrc" "$(HOME)/.zshrc"; do \
		[ -f "$$rc" ] || continue; \
		grep -q "$(BIN_DIR)" "$$rc" && continue; \
		echo 'export PATH="$(BIN_DIR):$$PATH"' >> "$$rc"; \
		echo "Added $(BIN_DIR) to PATH in $$rc"; \
	done
	@echo "Installed $(SHELL_BIN). Open a new terminal or run: source ~/.bashrc"

uninstall:
	@rm -f "$(SHELL_BIN)"
	@echo "Removed $(SHELL_BIN). Config $(CONFIG) was kept."

set-default-shell: install
	@command -v "$(SHELL_BIN)" > /dev/null 2>&1 || { echo "$(SHELL_BIN) not found in PATH"; exit 1; }
	@grep -qxF "$(SHELL_BIN)" /etc/shells || echo "$(SHELL_BIN)" | sudo tee -a /etc/shells
	@chsh -s "$(SHELL_BIN)"
	@echo "Default shell set to $(SHELL_BIN). Log out and back in to apply."

clean:
	@cargo clean
