// Package heap says how much the C heap holds, which has every value of Rust's.
package heap

/*
#include <stddef.h>
// Only a build with AddressSanitizer has it.
extern size_t __sanitizer_get_current_allocated_bytes(void) __attribute__((weak));
static size_t used(void) {
	return __sanitizer_get_current_allocated_bytes ? __sanitizer_get_current_allocated_bytes() : 0;
}
*/
import "C"

// Used is how many bytes are allocated, or 0 without AddressSanitizer.
func Used() int {
	return int(C.used())
}
