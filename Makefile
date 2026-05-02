.PHONY: all linux windows clean install-cross dist

# Binary name
BINARY := diskspeed

# Target triples
LINUX_TARGET := x86_64-unknown-linux-gnu
WINDOWS_TARGET := x86_64-pc-windows-gnu

# Output directory
DIST_DIR := dist

# Cargo flags
CARGO := cargo
RELEASE_FLAG := --release

all: linux windows

# ── Install cross-compilation targets ──────────────────────
install-cross:
	rustup target add $(LINUX_TARGET)
	rustup target add $(WINDOWS_TARGET)

# ── Linux x86_64 ──────────────────────────────────────────
linux: $(DIST_DIR)/$(BINARY)-linux-amd64

$(DIST_DIR)/$(BINARY)-linux-amd64:
	$(CARGO) build $(RELEASE_FLAG) --target $(LINUX_TARGET)
	@mkdir -p $(DIST_DIR)
	cp target/$(LINUX_TARGET)/release/$(BINARY) $(DIST_DIR)/$(BINARY)-linux-amd64
	@echo "✓ Linux binary → $(DIST_DIR)/$(BINARY)-linux-amd64"

# ── Windows x86_64 ────────────────────────────────────────
windows: $(DIST_DIR)/$(BINARY)-windows-amd64.exe

$(DIST_DIR)/$(BINARY)-windows-amd64.exe:
	$(CARGO) build $(RELEASE_FLAG) --target $(WINDOWS_TARGET)
	@mkdir -p $(DIST_DIR)
	cp target/$(WINDOWS_TARGET)/release/$(BINARY).exe $(DIST_DIR)/$(BINARY)-windows-amd64.exe
	@echo "✓ Windows binary → $(DIST_DIR)/$(BINARY)-windows-amd64.exe"

# ── Clean ─────────────────────────────────────────────────
clean:
	$(CARGO) clean
	rm -rf $(DIST_DIR)

# ── Dist (copy binaries without rebuilding) ───────────────
dist: linux windows
	@echo ""
	@echo "Build artifacts in $(DIST_DIR)/:"
	@ls -lh $(DIST_DIR)/
