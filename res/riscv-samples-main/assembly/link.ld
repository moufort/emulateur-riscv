MEMORY {
       RAM(rwx) : ORIGIN = 0, LENGTH   = 512K
}

ENTRY(_start)

SECTIONS
{
        .text :
        {
            . = 0x0 ;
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
}
