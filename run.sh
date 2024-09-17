#!/bin/bash
PROJECT_DIR="./Cargo"
cd "$PROJECT_DIR"

if [ "$1" == "r" ]; then
    echo "Compilation (release)"
    cargo build --release
    if [ $? -eq 0 ]; then
        echo "Exécution du projet (release)"
        ./target/release/$(basename "$PROJECT_DIR")
    else
        echo "Erreur de compilation (release)"
    fi
else
    echo "Compilation (debug)"
    cargo build
    if [ $? -eq 0 ]; then
        echo "Exécution du projet (debug)"
        ./target/debug/$(basename "$PROJECT_DIR")
    else
        echo "Erreur de compilation (debug)"
    fi
fi
