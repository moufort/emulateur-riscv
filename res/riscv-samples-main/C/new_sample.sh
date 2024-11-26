#!/bin/bash
set -e

SAMPLE_NAME="$1"
DIRNAME=$(cd $(dirname "$0") && pwd)


if [ "$SAMPLE_NAME" = "" ]
then
    echo "usage: $0 SAMPLE_NAME" 1>&2
    exit 1
fi

mkdir -p "$SAMPLE_NAME"

# File that should not be modified are linked
for file in Makefile crt0.S link.ld
do
    ln -s "../skel/$file" "$SAMPLE_NAME/"
done

# File that are to be modified are copied
for file in main.c .gitignore
do
    cp "$DIRNAME/skel/$file" "$SAMPLE_NAME/"
done

