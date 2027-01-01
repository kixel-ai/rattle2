/* Single-threaded driver of mir2llvm_wasm_rt. Only tests cover this ABI and
 * the accesses to linear memory. A caller frees with the original layout. */
typedef unsigned u32;
typedef struct { u32 next, live, heads[104]; } Heap;
typedef struct { u32 pages, more, head, index, header, base; } Plan;
typedef struct { const void *ptr; u32 len; } Slice;
extern unsigned char __heap_base;
extern u32 mir2llvm_wasm_rt_allocate(Heap *, Plan *, u32, u32, u32, u32);
extern _Bool mir2llvm_wasm_rt_resize(Heap *, Plan *, u32, u32, u32, u32, u32);
extern void mir2llvm_wasm_rt_pop(Heap *, u32, u32);
extern u32 mir2llvm_wasm_rt_release(Heap *, u32, u32, u32);
extern _Bool mir2llvm_wasm_rt_start(Heap *, Heap *, u32);
extern _Bool mir2llvm_wasm_rt_end(Heap *, Heap *);
extern int mir2llvm_wasm_rt_compare(const Slice *, const Slice *);

#define EXPORT(name) __attribute__((export_name(name), used))
static Heap heap, saved;

_Noreturn void mir2llvm_abort(void) {
	__builtin_trap();
}

/* No imports can reenter the allocator. Try amortized growth first. */
static Plan op;
static _Bool grow(void) {
	return op.pages && ((op.more > op.pages && __builtin_wasm_memory_grow(0, op.more) != ~0u)
		|| __builtin_wasm_memory_grow(0, op.pages) != ~0u);
}
static void *take(u32 size, u32 align) {
	return (void *)mir2llvm_wasm_rt_allocate(&heap, &op, (u32)&__heap_base, __builtin_wasm_memory_size(0), size, align);
}
EXPORT("allocate") void *mir2llvm_allocate(u32 size, u32 align) {
	if (!size) return (void *)align;
	void *ptr = take(size, align);
	if (!ptr && grow()) ptr = take(size, align);
	if (op.head) mir2llvm_wasm_rt_pop(&heap, op.index, *(u32 *)op.head);
	if (op.header) *(u32 *)op.header = op.base;
	return ptr;
}
void *mir2llvm_allocate_zeroed(u32 size, u32 align) {
	void *ptr = mir2llvm_allocate(size, align);
	return ptr ? __builtin_memset(ptr, 0, size) : 0;
}
EXPORT("deallocate") void mir2llvm_deallocate(void *ptr, u32 size, u32 align) {
	if (!size) return;
	if (!ptr) __builtin_trap();
	/* Match the proven allocator's representable-room guard before reading
	 * the over-alignment header. An invalid request must not dereference an
	 * arbitrary caller address on its way to the release sentinel. */
	const u32 most = 0x7ffffff0u;
	if (!align || (align & (align - 1)) || size > most
		|| (align > 16 && (align > most || size > most - align || align % 16)))
		__builtin_trap();
	u32 *raw = align > 16 ? (u32 *)((u32 *)ptr)[-1] : ptr;
	u32 next = mir2llvm_wasm_rt_release(&heap, (u32)raw, size, align);
	if (next == ~0u) __builtin_trap();
	*raw = next;
}
static _Bool resize(void *block, u32 old, u32 size, u32 align) {
	return mir2llvm_wasm_rt_resize(&heap, &op, __builtin_wasm_memory_size(0), (u32)block, old, size, align);
}
void *mir2llvm_reallocate(void *block, u32 old, u32 size, u32 align) {
	if (!old) return size ? mir2llvm_allocate(size, align) : (void *)align;
	if (size && (resize(block, old, size, align) || (grow() && resize(block, old, size, align)))) return block;
	void *ptr = size ? mir2llvm_allocate(size, align) : (void *)align;
	if (ptr) {
		if (size) __builtin_memcpy(ptr, block, old < size ? old : size);
		mir2llvm_deallocate(block, old, align);
	}
	return ptr;
}

EXPORT("live") u32 mir2llvm_live(void) { return heap.live; }
EXPORT("arena_start") _Bool mir2llvm_arena_start(void) { return mir2llvm_wasm_rt_start(&heap, &saved, (u32)&__heap_base); }
EXPORT("arena_end") void mir2llvm_arena_end(void) { if (!mir2llvm_wasm_rt_end(&heap, &saved)) __builtin_trap(); }

int mir2llvm_compare_bytes(const void *a, const void *b, u32 n) {
	return n ? mir2llvm_wasm_rt_compare(&(Slice){a, n}, &(Slice){b, n}) : 0;
}
int memcmp(const void *a, const void *b, u32 n) {
	return mir2llvm_compare_bytes(a, b, n);
}
int bcmp(const void *a, const void *b, u32 n) {
	return mir2llvm_compare_bytes(a, b, n);
}
