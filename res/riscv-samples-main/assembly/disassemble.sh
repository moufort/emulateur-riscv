#!/bin/bash

# This script disassemble a binary file that contains riscv code

if [ "$1" = "" ]
then
    echo "usage: $(basename $0) BIN_FILE" 1>&2
    exit 1
fi

if [ $(uname) = "Darwin" ]
then
	TOOLCHAIN=riscv64-elf
else
	TOOLCHAINE=riscv64-unknown-elf
fi

OBJCOPY=$TOOLCHAIN-objcopy
OBJDUMP=$TOOLCHAIN-objdump

ELF=$(mktemp)
$OBJCOPY -B riscv -I binary -O elf32-littleriscv --rename-section .data=.text "$1" "$ELF"
$OBJDUMP -d "$ELF"
rm -f "$ELF"
