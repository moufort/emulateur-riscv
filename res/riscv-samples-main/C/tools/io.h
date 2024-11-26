#ifndef __IO_H__
#define __IO_H__

#include <stdint.h>

/// Use the SYS_WRITE0(0x4) semihosting call to display a string
void puts(const char *message);

/// Use the SYS_WRITEC(0x3) semihosting call to display a character
void putchar(char c);

// Display a 32 bits value in hexadecimal representation
void puthex(uint32_t value);

#endif // __IO_H__
