/* We declare our two memory regions */
MEMORY {
    /* FLASH is readable and executable */
    FLASH (rx) : ORIGIN = 0x0C000000, LENGTH = 64K
    /* ram is readable and writable */
    SRAM (rw)   : ORIGIN = 0x20000000, LENGTH = 8K
}

/* then we declare our output sections, what input sections they should contain,
 * and where they should be located in memory. */
SECTIONS {
    /* map all executable and read-only sections to FLASH */
    .text : { 
        *(.text)
        *(.text.*)
    } > FLASH

    .rodata : { 
        *(.rodata)
        *(.rodata.*)
    } > FLASH

    .ARM.exidx : {
        *(.ARM.exidx)
    } > FLASH


    /* map zero-initialized data to SRAM */
    .bss : {
        *(.bss)
        *(.bss.*)
    } > SRAM
    
    /* map initialized ram data to SRAM, but stored in FLASH */
    .data : {
        *(.data)
        *(.data.*)
    } > SRAM AT> FLASH
}
