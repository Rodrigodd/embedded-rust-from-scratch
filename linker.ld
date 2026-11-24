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
    /* define the .vector_table at start of FLASH */
    .vector_table ORIGIN(FLASH) : {
        /* initial Stack Pointer.
         * Start at the end of SRAM (SP decreases as stack grows) */
        LONG(ORIGIN(SRAM) + LENGTH(SRAM))
        /* initial Program Counter and `Reset` exception handler.
         * Points to the `_start` function */
        LONG(_start)
        /* Fill the rest of Vector Table with 0s for now. This microcontroller
         * reserves 32 external interrupts on top of the 15 default exceptions */
        FILL(0x00)
        . += 4 * (15 - 1 + 32);
    }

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


    /* map zero-initialized data to SRAM, 4-byte aligned */
    .bss : ALIGN(4) {
        *(.bss)
        *(.bss.*)
        /* also align the end address of the section */
        . = ALIGN(4);
    } > SRAM

    /* map initialized ram data to SRAM, but stored in FLASH, 4-byte aligned */
    .data : ALIGN(4) {
        *(.data)
        *(.data.*)
        /* also align the end address of the section */
        . = ALIGN(4);
    } > SRAM AT> FLASH
}


/* declare symbols for initializing SRAM at runtime */
bss_start = ADDR(.bss);
bss_end = bss_start + SIZEOF(.bss);

data_start = ADDR(.data);
data_end = data_start + SIZEOF(.data);

load_data_start = LOADADDR(.data);
