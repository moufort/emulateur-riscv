#include <stdint.h>


volatile char *stdin  = (char *)0x40000000;
volatile char *stdout = (char *)0x40000004;
volatile char *stderr = (char *)0x40000008;

char getchar() {
    return *stdin;
}

void putchar(char c) {
    *stdout = c;
}

void puts(const char *s) {
    while (*s) {
	putchar(*s++);
    }
}

void eputchar(char c) {
    *stderr = c;
}

void eputs(const char *s) {
    while (*s) {
	eputchar(*s++);
    }
}

#define BUFF_SIZE 12

void prompt_and_display(void) {
    puts("Input a word> ");

    char buff[BUFF_SIZE];
    int len = 0;

    for (char c = getchar() ; len < BUFF_SIZE - 1 && c != '\n'; len++) {
	buff[len] = c;
	c = getchar();
    }

    buff[len] = '\0';
    
    puts("You wrote: '");
    puts(buff);
    puts("'\n");
}

void main(void) {
    puts("Hello world\n");
    eputs("Hello error world\n");

    for (;;) {
	prompt_and_display();
    }
}
