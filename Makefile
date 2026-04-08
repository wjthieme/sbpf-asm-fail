# Solana SDK and toolchain paths
SOLANA_SDK?=$(HOME)/.cache/solana/v1.41
LLVM_DIR?=$(SOLANA_SDK)/platform-tools/llvm
CLANG:=$(LLVM_DIR)/bin/clang
LD:=$(LLVM_DIR)/bin/ld.lld

# Set src/out directory and compiler flags
SRC:=src
OUT:=build
DEPLOY:=deploy
ARCH:=-target sbf -march=bpfel+solana
LDFLAGS:=-shared -z notext --image-base 0x100000000 --strip-debug

# Define the target
TARGET:=$(DEPLOY)/fail.so

# Default target
all: $(TARGET)

# Build shared object
$(TARGET): $(OUT)/fail.o ${SRC}/fail.ld
	$(LD) $(LDFLAGS) -T ${SRC}/fail.ld -o $@ $<

# Compile assembly
$(OUT)/fail.o: ${SRC}/fail.s
	mkdir -pv $(OUT)
	$(CLANG) -Os $(ARCH) -c -o $@ $<

# Prepare for deploy
deploy:
	@if [ ! -f $(DEPLOY)/fail_keypair.json ]; then \
		echo "fail_keypair.json does not exist. Creating..."; \
		solana-keygen new --no-bip39-passphrase --outfile $(DEPLOY)/fail_keypair.json; \
	fi

.PHONY: test
test: $(TARGET)
	cargo test

# Cleanup
.PHONY: clean
clean:
	rm -f -rv $(OUT)

# Deploy rule can be run separately
.PHONY: deploy
