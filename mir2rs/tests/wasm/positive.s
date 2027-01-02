probe_u8_16_const:
.functype probe_u8_16_const (i32, i32) -> ()
.local v128

local.get 1
i32.const 128
local.get 0
v128.load 0:p2align=0
local.tee 2
i8x16.extract_lane_u 0
i32.const 7
i32.and
i32.shr_u
i8x16.splat
i32.const 128
local.get 2
i8x16.extract_lane_u 1
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 1
i32.const 128
local.get 2
i8x16.extract_lane_u 2
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 2
i32.const 128
local.get 2
i8x16.extract_lane_u 3
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 3
i32.const 128
local.get 2
i8x16.extract_lane_u 4
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 4
i32.const 128
local.get 2
i8x16.extract_lane_u 5
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 5
i32.const 128
local.get 2
i8x16.extract_lane_u 6
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 6
i32.const 128
local.get 2
i8x16.extract_lane_u 7
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 7
i32.const 128
local.get 2
i8x16.extract_lane_u 8
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 8
i32.const 128
local.get 2
i8x16.extract_lane_u 9
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 9
i32.const 128
local.get 2
i8x16.extract_lane_u 10
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 10
i32.const 128
local.get 2
i8x16.extract_lane_u 11
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 11
i32.const 128
local.get 2
i8x16.extract_lane_u 12
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 12
i32.const 128
local.get 2
i8x16.extract_lane_u 13
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 13
i32.const 128
local.get 2
i8x16.extract_lane_u 14
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 14
i32.const 128
local.get 2
i8x16.extract_lane_u 15
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 15
v128.store 0:p2align=0

end_function
probe_u8_16_var:
.functype probe_u8_16_var (i32, i32, i32) -> ()
.local v128

local.get 2
local.get 0
i32.const 255
i32.and
local.tee 0
local.get 1
v128.load 0:p2align=0
local.tee 3
i8x16.extract_lane_u 0
i32.const 7
i32.and
i32.shr_u
i8x16.splat
local.get 0
local.get 3
i8x16.extract_lane_u 1
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 1
local.get 0
local.get 3
i8x16.extract_lane_u 2
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 2
local.get 0
local.get 3
i8x16.extract_lane_u 3
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 3
local.get 0
local.get 3
i8x16.extract_lane_u 4
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 4
local.get 0
local.get 3
i8x16.extract_lane_u 5
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 5
local.get 0
local.get 3
i8x16.extract_lane_u 6
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 6
local.get 0
local.get 3
i8x16.extract_lane_u 7
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 7
local.get 0
local.get 3
i8x16.extract_lane_u 8
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 8
local.get 0
local.get 3
i8x16.extract_lane_u 9
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 9
local.get 0
local.get 3
i8x16.extract_lane_u 10
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 10
local.get 0
local.get 3
i8x16.extract_lane_u 11
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 11
local.get 0
local.get 3
i8x16.extract_lane_u 12
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 12
local.get 0
local.get 3
i8x16.extract_lane_u 13
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 13
local.get 0
local.get 3
i8x16.extract_lane_u 14
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 14
local.get 0
local.get 3
i8x16.extract_lane_u 15
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 15
v128.store 0:p2align=0

end_function
probe_u8_8_const:
.functype probe_u8_8_const (i32, i32) -> ()
.local v128

local.get 1
i32.const 128
local.get 0
v128.load64_zero 0:p2align=0
local.tee 2
i8x16.extract_lane_u 0
i32.const 7
i32.and
i32.shr_u
i8x16.splat
i32.const 128
local.get 2
i8x16.extract_lane_u 1
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 1
i32.const 128
local.get 2
i8x16.extract_lane_u 2
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 2
i32.const 128
local.get 2
i8x16.extract_lane_u 3
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 3
i32.const 128
local.get 2
i8x16.extract_lane_u 4
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 4
i32.const 128
local.get 2
i8x16.extract_lane_u 5
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 5
i32.const 128
local.get 2
i8x16.extract_lane_u 6
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 6
i32.const 128
local.get 2
i8x16.extract_lane_u 7
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 7
v128.store64_lane 0:p2align=0, 0

end_function
probe_u8_8_var:
.functype probe_u8_8_var (i32, i32, i32) -> ()
.local v128

local.get 2
local.get 0
i32.const 255
i32.and
local.tee 0
local.get 1
v128.load64_zero 0:p2align=0
local.tee 3
i8x16.extract_lane_u 0
i32.const 7
i32.and
i32.shr_u
i8x16.splat
local.get 0
local.get 3
i8x16.extract_lane_u 1
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 1
local.get 0
local.get 3
i8x16.extract_lane_u 2
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 2
local.get 0
local.get 3
i8x16.extract_lane_u 3
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 3
local.get 0
local.get 3
i8x16.extract_lane_u 4
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 4
local.get 0
local.get 3
i8x16.extract_lane_u 5
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 5
local.get 0
local.get 3
i8x16.extract_lane_u 6
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 6
local.get 0
local.get 3
i8x16.extract_lane_u 7
i32.const 7
i32.and
i32.shr_u
i8x16.replace_lane 7
v128.store64_lane 0:p2align=0, 0

end_function
probe_u16_8_const:
.functype probe_u16_8_const (i32, i32) -> ()
.local v128

local.get 1
i32.const 32768
local.get 0
v128.load 0:p2align=0
local.tee 2
i16x8.extract_lane_u 0
i32.const 15
i32.and
i32.shr_u
i16x8.splat
i32.const 32768
local.get 2
i16x8.extract_lane_u 1
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 1
i32.const 32768
local.get 2
i16x8.extract_lane_u 2
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 2
i32.const 32768
local.get 2
i16x8.extract_lane_u 3
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 3
i32.const 32768
local.get 2
i16x8.extract_lane_u 4
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 4
i32.const 32768
local.get 2
i16x8.extract_lane_u 5
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 5
i32.const 32768
local.get 2
i16x8.extract_lane_u 6
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 6
i32.const 32768
local.get 2
i16x8.extract_lane_u 7
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 7
v128.store 0:p2align=0

end_function
probe_u16_8_var:
.functype probe_u16_8_var (i32, i32, i32) -> ()
.local v128

local.get 2
local.get 0
i32.const 65535
i32.and
local.tee 0
local.get 1
v128.load 0:p2align=0
local.tee 3
i16x8.extract_lane_u 0
i32.const 15
i32.and
i32.shr_u
i16x8.splat
local.get 0
local.get 3
i16x8.extract_lane_u 1
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 1
local.get 0
local.get 3
i16x8.extract_lane_u 2
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 2
local.get 0
local.get 3
i16x8.extract_lane_u 3
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 3
local.get 0
local.get 3
i16x8.extract_lane_u 4
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 4
local.get 0
local.get 3
i16x8.extract_lane_u 5
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 5
local.get 0
local.get 3
i16x8.extract_lane_u 6
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 6
local.get 0
local.get 3
i16x8.extract_lane_u 7
i32.const 15
i32.and
i32.shr_u
i16x8.replace_lane 7
v128.store 0:p2align=0

end_function
