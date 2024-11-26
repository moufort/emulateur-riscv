# Toolchain to use

ifeq ($(shell uname), Darwin)
	TOOLCHAIN=riscv64-elf
else
	TOOLCHAIN=riscv64-unknown-elf
endif

CC = $(TOOLCHAIN)-gcc
AS = $(TOOLCHAIN)-as
OBJCOPY = $(TOOLCHAIN)-objcopy

ARCH=rv32i
ABI=ilp32

# Compile and link flags
#CFLAGS  = -ffreestanding
CFLAGS += -march=$(ARCH)
CFLAGS += -mabi=$(ABI)

ASFLAGS = $(CFLAGS)

LDFLAGS = -Wl,-T,$(LINK_SCRIPT)
CFLAGS  += -ffreestanding
LDFLAGS += -nostartfiles
LDFLAGS += -nostdlib
LDFLAGS += -march=$(ARCH)
LDFLAGS += -mabi=$(ABI)


OBJCOPY += -S
OBJCOPY += -O binary


S_FILES=$(wildcard *.S)
BIN_FILES=$(S_FILES:.S=.bin)

LINK_SCRIPT=link.ld

.PHONY: all
all: $(BIN_FILES)

%.elf: %.S $(LINK_SCRIPT)
	$(CC) $(CFLAGS) -o $@ $(LDFLAGS) $<

%.bin: %.elf
	$(OBJCOPY) -S $< $@


.PHONY: clean
clean:
	$(RM) *.bin
	$(RM) *.elf
