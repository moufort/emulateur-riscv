MEMORY {
       RAM(rwx) : ORIGIN = 0, LENGTH   = 512K
}

__stack_size = 4K;

ENTRY(_start)

SECTIONS
{
        .text :
        {
            . = 0x100 ;
            crt0.o
            *(.text*)
            *(.rodata*)
            *(.srodata*)
            . = ALIGN(4) ;
        } > RAM

        .data :
        {
            *(.data*)
            . = ALIGN(4) ;
        } > RAM

        .bss (NOLOAD) :
        {
            __bss_start = .;
            *(.bss*)
            *(.sbss*)
            __bss_end  = .;
            . = ALIGN(4) ;
            . += __stack_size;
            __stack_top = . ;
        } > RAM

}
