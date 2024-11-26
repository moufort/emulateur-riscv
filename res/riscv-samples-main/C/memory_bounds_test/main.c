#include <stdint.h>

#include "io.h"

// Start of ram
volatile const uint32_t *RAM = 0;
volatile uint32_t flag = 0;

void main(void) {
    
    // Read RAM until the emulator blows
    for (unsigned int i = 0 ; ; i+=4) {
	unsigned int idx = i >> 2;
	if ((i & 0xfff) == 0) {
	    puthex(i);
	    puts(": ");
	    puthex(RAM[idx]);
	    putchar('\n');
	}
	if (i == RAM[idx]) {
	    flag = ! flag;
	}
    }
}
