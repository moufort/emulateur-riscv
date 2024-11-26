# Toolchain to use

ifeq ($(shell uname), Darwin)
	TOOLCHAIN=riscv64-elf
else
	TOOLCHAIN=riscv64-unknown-elf
endif

CC = $(TOOLCHAIN)-gcc
OBJCOPY = $(TOOLCHAIN)-objcopy

# Emulator
EMU      = cargo r --bin rivemul -- 
EMUFLAGS = -r 0x100

# Compile and link flags
CFLAGS  = -ffreestanding
CFLAGS += -march=rv32i
CFLAGS += -mabi=ilp32

ASFLAGS = $(CFLAGS)

LDFLAGS = -Wl,-T,$(LINK_SCRIPT)
CFLAGS  += -ffreestanding
LDFLAGS += -nostartfiles
LDFLAGS += -nostdlib
LDFLAGS += -march=rv32i
LDFLAGS += -mabi=ilp32


OBJCOPY += -S
OBJCOPY += -O binary



CSRC=$(wildcard *.c)
LINK_SCRIPT=link.ld

OBJS  = crt0.o
OBJS += $(CSRC:.c=.o)

FOLDER_NAME := $(shell basename "$(CURDIR)")
OUTPUT=$(FOLDER_NAME).bin
ELF=$(FOLDER_NAME).elf


.PHONY: all
all: $(OUTPUT)

$(OUTPUT): $(ELF)
	$(OBJCOPY) -S $< $@

%.elf: $(OBJS) $(LINK_SCRIPT)
	$(CC) -o $@ $(LDFLAGS) $(OBJS)

crt0.o: crt0.S

.PHONY: clean
clean:
	$(RM) $(OBJS)
	$(RM) $(OUTPUT)
	$(RM) $(ELF)
	$(RM) makefile.dep

.PHONY: run
run: $(OUTPUT)
	$(EMU) $(EMUFLAGS) $<

makefile.dep: Makefile
	$(CC) $(CFLAGS) -MM $(CSRC) > $@

include makefile.dep
