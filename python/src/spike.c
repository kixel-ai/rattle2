// Written by mir2c from Rattle's MIR. Rattle's proof covers that MIR. Only tests check this C.
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

_Static_assert(sizeof(void *) == 8, "the MIR is laid out for 64-bit pointers");
_Static_assert(__BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__, "the MIR is laid out for little endian");

struct core_slice_RefSlice__u8 {
    unsigned char *f0;
    uint64_t f1;
};

struct spike_Cell {
    uint8_t f0;
    uint32_t f1;
    uint16_t f2;
};

struct array__4__spike_Cell {
    struct spike_Cell e[4];
};

uint64_t spike_sum(struct core_slice_RefSlice__u8 _0);
uint64_t spike_tally(struct core_slice_RefSlice__u8 _0);
static uint64_t core_slice_impl_RefSlice_a_T_3_len__u8(struct core_slice_RefSlice__u8 _0);
static uint8_t core_num_unsigned_arithmetic_impl_u8_wrapping_add(uint8_t _0, uint8_t _1);
static uint16_t core_num_unsigned_arithmetic_impl_u16_wrapping_mul(uint16_t _0, uint16_t _1);
static uint32_t core_num_unsigned_arithmetic_impl_u32_wrapping_sub(uint32_t _0, uint32_t _1);
static uint64_t core_num_unsigned_arithmetic_impl_u64_wrapping_mul(uint64_t _0, uint64_t _1);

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

// spike::tally
uint64_t spike_tally(struct core_slice_RefSlice__u8 _0) {
    uint64_t _1 = 0;
    unsigned char *_2 = 0;
    uint64_t _3 = 0;
    uint64_t _4 = 0;
    uint64_t _5 = 0;
    struct spike_Cell _6 = {0};
    struct array__4__spike_Cell _7 = {0};
    uint8_t _8 = 0;
    uint64_t _9 = 0;
    uint64_t _10 = 0;
    uint8_t _11 = 0;
    unsigned char *_12 = 0;
    uint64_t _13 = 0;
    uint64_t _14 = 0;
    uint8_t _15 = 0;
    uint8_t _16 = 0;
    uint8_t _17 = 0;
    uint8_t _18 = 0;
    uint16_t _19 = 0;
    uint16_t _20 = 0;
    uint16_t _21 = 0;
    uint16_t _22 = 0;
    uint32_t _23 = 0;
    uint32_t _24 = 0;
    uint32_t _25 = 0;
    uint64_t _26 = 0;
    uint64_t _27 = 0;
    uint8_t _28 = 0;
    uint8_t _29 = 0;
    uint32_t _30 = 0;
    uint16_t _31 = 0;
    uint64_t _32 = 0;
    uint64_t _33 = 0;
    uint64_t _34 = 0;
    uint64_t _35 = 0;
    uint64_t _36 = 0;
    uint64_t _37 = 0;
    uint64_t _38 = 0;
    unsigned char *_39 = 0;
    uint64_t _41 = 0;
    unsigned char *_45 = 0;
    {
        _Alignas(4) unsigned char storage1[32];
        _2 = storage1;
        _6 = (struct spike_Cell){UINT64_C(0), UINT64_C(0), UINT64_C(0)};
        for (uint64_t i2 = 0; i2 < UINT64_C(4); i2++) {
            _7.e[i2] = _6;
        }
        for (uint64_t i3 = 0; i3 < UINT64_C(4); i3++) {
            memcpy(_2 + (int64_t)(UINT64_C(0) + i3 * UINT64_C(8) + UINT64_C(6)), &(uint8_t){_7.e[i3].f0}, 1);
            memcpy(_2 + (int64_t)(UINT64_C(0) + i3 * UINT64_C(8)), &(uint32_t){_7.e[i3].f1}, 4);
            memcpy(_2 + (int64_t)(UINT64_C(0) + i3 * UINT64_C(8) + UINT64_C(4)), &(uint16_t){_7.e[i3].f2}, 2);
        }
        _3 = UINT64_C(0);
        {
            for (;;) {
                _9 = _3;
                _10 = core_slice_impl_RefSlice_a_T_3_len__u8(_0);
                _8 = _9 < _10;
                if (_8) {
                    _13 = _3;
                    _41 = _0.f1;
                    _39 = _0.f0;
                    _41 = _41 - _13;
                    _41 = _41 - UINT64_C(1);
                    _45 = (unsigned char *)((uintptr_t)_39 + _13);
                    memcpy(&_11, _45, 1);
                    _3 = _3 + UINT64_C(1);
                    _15 = (uint8_t)((uint64_t)_11 % (uint64_t)UINT64_C(4));
                    _14 = (uint64_t)_15;
                    _45 = (unsigned char *)((uintptr_t)_2 + _14 * UINT64_C(8));
                    _12 = (unsigned char *)((uintptr_t)_45 + UINT64_C(0));
                    _16 = _11;
                    if (_16 == UINT64_C(0)) {
                        goto end5;
                    } else if (_16 == UINT64_C(9) || _16 == UINT64_C(10) || _16 == UINT64_C(32)) {
                        memcpy(&_18, _12 + (int64_t)(UINT64_C(6)), 1);
                        _17 = core_num_unsigned_arithmetic_impl_u8_wrapping_add(_18, _11);
                        memcpy(_12 + (int64_t)(UINT64_C(6)), &(uint8_t){_17}, 1);
                    } else if (_16 == UINT64_C(255)) {
                        goto end4;
                    } else {
                        memcpy(&_21, _12 + (int64_t)(UINT64_C(4)), 2);
                        _20 = core_num_unsigned_arithmetic_impl_u16_wrapping_mul(_21, UINT64_C(31));
                        _22 = (uint16_t)_11;
                        _19 = (uint16_t)((uint64_t)_20 ^ (uint64_t)_22);
                        memcpy(_12 + (int64_t)(UINT64_C(4)), &(uint16_t){_19}, 2);
                    }
                    memcpy(&_24, _12, 4);
                    _25 = (uint32_t)_11;
                    _23 = core_num_unsigned_arithmetic_impl_u32_wrapping_sub(_24, _25);
                    memcpy(_12, &(uint32_t){_23}, 4);
                } else {
                    goto end4;
                }
                end5:;
            }
        }
        end4:;
        _27 = core_slice_impl_RefSlice_a_T_3_len__u8(_0);
        _26 = (uint64_t)_27;
        _4 = UINT64_C(14695981039346656037) ^ _26;
        _5 = UINT64_C(0);
        {
            for (;;) {
                _28 = _5 < UINT64_C(4);
                if (_28) {
                    _32 = _5;
                    _45 = (unsigned char *)((uintptr_t)_2 + _32 * UINT64_C(8));
                    memcpy(&_29, _45 + (int64_t)(UINT64_C(6)), 1);
                    _45 = (unsigned char *)((uintptr_t)_2 + _32 * UINT64_C(8));
                    memcpy(&_30, _45, 4);
                    _45 = (unsigned char *)((uintptr_t)_2 + _32 * UINT64_C(8));
                    memcpy(&_31, _45 + (int64_t)(UINT64_C(4)), 2);
                    _33 = core_num_unsigned_arithmetic_impl_u64_wrapping_mul(_4, UINT64_C(1099511628211));
                    _34 = (uint64_t)_29;
                    _4 = _33 ^ _34;
                    _35 = core_num_unsigned_arithmetic_impl_u64_wrapping_mul(_4, UINT64_C(1099511628211));
                    _36 = (uint64_t)_30;
                    _4 = _35 ^ _36;
                    _37 = core_num_unsigned_arithmetic_impl_u64_wrapping_mul(_4, UINT64_C(1099511628211));
                    _38 = (uint64_t)_31;
                    _4 = _37 ^ _38;
                    _5 = _5 + UINT64_C(1);
                } else {
                    goto end6;
                }
            }
        }
        end6:;
        _1 = _4;
    }
    return _1;
}

// core::slice::impl-RefSlice-a-T-3::len
static uint64_t core_slice_impl_RefSlice_a_T_3_len__u8(struct core_slice_RefSlice__u8 _0) {
    uint64_t _1 = 0;
    _1 = _0.f1;
    return _1;
}

// core::num::unsigned::arithmetic::impl-u8::wrapping_add
static uint8_t core_num_unsigned_arithmetic_impl_u8_wrapping_add(uint8_t _0, uint8_t _1) {
    uint8_t _2 = 0;
    _2 = (uint8_t)((uint64_t)_0 + (uint64_t)_1);
    return _2;
}

// core::num::unsigned::arithmetic::impl-u16::wrapping_mul
static uint16_t core_num_unsigned_arithmetic_impl_u16_wrapping_mul(uint16_t _0, uint16_t _1) {
    uint16_t _2 = 0;
    _2 = (uint16_t)((uint64_t)_0 * (uint64_t)_1);
    return _2;
}

// core::num::unsigned::arithmetic::impl-u32::wrapping_sub
static uint32_t core_num_unsigned_arithmetic_impl_u32_wrapping_sub(uint32_t _0, uint32_t _1) {
    uint32_t _2 = 0;
    _2 = (uint32_t)((uint64_t)_0 - (uint64_t)_1);
    return _2;
}

// core::num::unsigned::arithmetic::impl-u64::wrapping_mul
static uint64_t core_num_unsigned_arithmetic_impl_u64_wrapping_mul(uint64_t _0, uint64_t _1) {
    uint64_t _2 = 0;
    _2 = _0 * _1;
    return _2;
}
