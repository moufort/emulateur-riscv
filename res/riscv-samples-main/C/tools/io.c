#include <stdint.h>

// This function allows to make a semihosting call to the emulator
extern uint32_t sh_call(uint32_t operation, uint32_t parameter);


#define SYS_WRITEC 0x3
#define SYS_WRITE0 0x4

// Use the SYS_WRITE0(0x4) semihosting call to display a string
void puts(const char *message) {
    sh_call(SYS_WRITE0, (uint32_t) message);
}

// Use the SYS_WRITEC(0x3) semihosting call to display a character
void putchar(char c) {
    sh_call(SYS_WRITEC, (uint32_t) &c);
}

void put_hex_digit(char c) {
    if (c >= 0 && c <= 9)
	putchar('0' + c);
    else if (c >= 10 && c < 16)
	putchar('a' + c - 10);
    else
	putchar('-');
}

// Display a u32 in hexadecimal representation
void puthex(uint32_t value) {
    putchar('0');
    putchar('x');
    for (int i = 7 ; i > 0 ; --i) {
	char c = (value >> (i*4)) & 0xf;
	put_hex_digit(c);
    }
    put_hex_digit(value & 0xf);
}
