; atomic_ops.asm
; Для NASM: nasm -f win64 atomic_ops.asm -o atomic_ops.obj

section .text

; void AtomicRelaxedStore(uintptr_t* pointer, uintptr_t value)
; pointer -> RCX, value -> RDX
global AtomicRelaxedStore
AtomicRelaxedStore:
    mov [rcx], rdx
    ret

; void AtomicReleaseStore(uintptr_t* pointer, uintptr_t value)  
global AtomicReleaseStore
AtomicReleaseStore:
    mov [rcx], rdx
    sfence
    ret

; void AtomicSeqCstStore(uintptr_t* pointer, uintptr_t value)
global AtomicSeqCstStore
AtomicSeqCstStore:
    mov [rcx], rdx
    mfence
    ret

; uintptr_t AtomicRelaxedLoad(uintptr_t* pointer)
; pointer -> RCX, return -> RAX
global AtomicRelaxedLoad
AtomicRelaxedLoad:
    mov rax, [rcx]
    ret

; uintptr_t AtomicAcquireLoad(uintptr_t* pointer)
global AtomicAcquireLoad
AtomicAcquireLoad:
    mov rax, [rcx]
    lfence
    ret

; uintptr_t AtomicSeqCstLoad(uintptr_t* pointer)
global AtomicSeqCstLoad
AtomicSeqCstLoad:
    mov rax, [rcx]
    mfence
    ret

; uintptr_t AtomicSeqCstExchange(uintptr_t* pointer, uintptr_t value)
; pointer -> RCX, value -> RDX, return -> RAX
global AtomicSeqCstExchange
AtomicSeqCstExchange:
    mov rax, rdx        ; value -> rax (возвращаемое значение)
    xchg [rcx], rax     ; атомарный обмен
    ret                 ; старое значение уже в rax