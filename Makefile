# Makefile for zero_shell

# Variables
PREFIX ?= $(HOME)/.local
BIN_DIR = $(PREFIX)/bin
NAME = zero_shell
CONFIG_FILE = $(HOME)/.zeroshrc

# Targets
all: build

build:
	@echo "Building zero_shell..."
	@cargo build --release

install: all
	@echo "Installing zero_shell for the current user..."
	@install -d -m 755 "$(BIN_DIR)"
	@install -m 755 "target/release/$(NAME)" "$(BIN_DIR)"
	@if [ ! -f "$(CONFIG_FILE)" ]; then \
		echo "Creating default config file at $(CONFIG_FILE)..."; \
		echo "# zero_shell configuration file" > "$(CONFIG_FILE)"; \
		echo "export HISTFILE=\"$$HOME/.zsh_history\"" >> "$(CONFIG_FILE)"; \
		echo "export HISTSIZE=1000" >> "$(CONFIG_FILE)"; \
	fi
	@for rc in "$$HOME/.zshrc" "$$HOME/.bashrc"; do \
		if [ -f "$$rc" ]; then \
			if grep -q '^# .*export PATH=.*$(PREFIX)/bin' "$$rc"; then \
				sed -i 's/^# \(.*export PATH=.*$(PREFIX)\/bin.*\)/\1/' "$$rc"; \
				echo "Uncommented PATH in $$rc"; \
			elif ! grep -q '$(BIN_DIR)' "$$rc"; then \
				echo 'export PATH="$(BIN_DIR):$$PATH"' >> "$$rc"; \
				echo "Added $(BIN_DIR) to PATH in $$rc"; \
			fi \
		fi \
	done
	@echo "Installation complete. Open a new terminal or run: source ~/.zshrc"


uninstall:
	@echo "Uninstalling zero_shell..."
	@rm -f "$(BIN_DIR)/$(NAME)"
	@echo "Note: The configuration file at $(CONFIG_FILE) has not been removed."
	@echo "Uninstall complete."

clean:
	@echo "Cleaning up..."
	@cargo clean
	@echo "Cleanup complete."

.PHONY: all build install uninstall clean
