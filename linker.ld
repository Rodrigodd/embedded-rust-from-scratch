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
        
        /* Exception handlers */
        KEEP(*(.vector_table.handlers))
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

/* Mark `Reset` as the entry so the linker does not warn about
 * a missing `_start` */
ENTRY(Reset)

PROVIDE(NMI = DefaultExceptionHandler);
PROVIDE(HardFault = DefaultExceptionHandler);
PROVIDE(SVCall = DefaultExceptionHandler);
PROVIDE(PendSV = DefaultExceptionHandler);
PROVIDE(SysTick = DefaultExceptionHandler);
PROVIDE(SYSTEM = DefaultExceptionHandler);
PROVIDE(WDT = DefaultExceptionHandler);
PROVIDE(RTC = DefaultExceptionHandler);
PROVIDE(EIC = DefaultExceptionHandler);
PROVIDE(NVMCTRL = DefaultExceptionHandler);
PROVIDE(DMAC = DefaultExceptionHandler);
PROVIDE(EVSYS = DefaultExceptionHandler);
PROVIDE(SERCOM0 = DefaultExceptionHandler);
PROVIDE(SERCOM1 = DefaultExceptionHandler);
PROVIDE(TC0 = DefaultExceptionHandler);
PROVIDE(TC1 = DefaultExceptionHandler);
PROVIDE(TC2 = DefaultExceptionHandler);
PROVIDE(TCC0 = DefaultExceptionHandler);
PROVIDE(ADC0 = DefaultExceptionHandler);
PROVIDE(AC = DefaultExceptionHandler);
