        .global _start
_start: 
        la a1, hello
        li a0, 0x4
	slli x0, x0, 0x1f
	ebreak
	srai x0, x0, 7

        .data
hello:  
        .asciz "Hello world\n"
	
	
		
