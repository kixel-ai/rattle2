// Written by mir2c. Rattle proved the MIR that this comes from. Only tests check this translation.
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

_Static_assert(sizeof(void *) == 8, "the MIR is laid out for 64-bit pointers");
_Static_assert(__BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__, "the MIR is laid out for little endian");

struct core_slice_RefSlice__u8 {
    unsigned char *f0;
    uint64_t f1;
};

uint64_t spike_sum(struct core_slice_RefSlice__u8 _0);
static uint64_t core_slice_impl_RefSlice_a_T_3_len__u8(struct core_slice_RefSlice__u8 _0);

// spike::sum
uint64_t spike_sum(struct core_slice_RefSlice__u8 _0) {
    uint64_t _1 = 0;
    uint64_t _2 = 0;
    uint64_t _3 = 0;
    uint8_t _4 = 0;
    uint64_t _5 = 0;
    uint64_t _6 = 0;
    uint64_t _7 = 0;
    uint64_t _8 = 0;
    uint8_t _9 = 0;
    unsigned char *_10 = 0;
    uint64_t _12 = 0;
    unsigned char *_16 = 0;
    _2 = UINT64_C(0);
    _3 = UINT64_C(0);
    {
        for (;;) {
            _5 = _3;
            _6 = core_slice_impl_RefSlice_a_T_3_len__u8(_0);
            _4 = _5 < _6;
            if (_4) {
                _8 = _3;
                _12 = _0.f1;
                _10 = _0.f0;
                _12 = _12 - _8;
                _12 = _12 - UINT64_C(1);
                _16 = (unsigned char *)((uintptr_t)_10 + _8);
                memcpy(&_9, _16, 1);
                _7 = (uint64_t)_9;
                _2 = _2 + _7;
                _3 = _3 + UINT64_C(1);
            } else {
                goto end1;
            }
        }
    }
    end1:;
    _1 = _2;
    return _1;
}

// core::slice::impl-RefSlice-a-T-3::len
static uint64_t core_slice_impl_RefSlice_a_T_3_len__u8(struct core_slice_RefSlice__u8 _0) {
    uint64_t _1 = 0;
    _1 = _0.f1;
    return _1;
}
