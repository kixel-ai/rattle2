;; What a module with the garbage collector's arrays can do alone, for `bench.mjs` to time each by itself.
(module
	(type $bytes (array (mut i8)))
	(type $one (sub final (struct (field i32))))
	(type $any (array (mut eqref)))
	(type $ones (array (mut (ref null $one))))
	(memory (export "memory") 4)
	(global (export "heap") i32 (i32.const 1024))

	;; For a host that puts bytes into an array one by one.
	(func (export "new") (param i32) (result (ref $bytes)) (array.new_default $bytes (local.get 0)))
	(func (export "set") (param (ref null $bytes) i32 i32) (array.set $bytes (local.get 0) (local.get 1) (local.get 2)))
	(func (export "get") (param (ref null $bytes) i32) (result i32) (array.get_u $bytes (local.get 0) (local.get 1)))

	;; Between an array and linear memory, for which WebAssembly has no instruction.
	(func (export "copy_in") (param $at i32) (param $count i32) (result (ref $bytes))
		(local $to (ref $bytes)) (local $i i32)
		(local.set $to (array.new_default $bytes (local.get $count)))
		(block $end (loop $next
			(br_if $end (i32.ge_u (local.get $i) (local.get $count)))
			(array.set $bytes (local.get $to) (local.get $i) (i32.load8_u (i32.add (local.get $at) (local.get $i))))
			(local.set $i (i32.add (local.get $i) (i32.const 1)))
			(br $next)))
		(local.get $to))
	(func (export "copy_out") (param $from (ref null $bytes)) (param $at i32) (param $count i32)
		(local $i i32)
		(block $end (loop $next
			(br_if $end (i32.ge_u (local.get $i) (local.get $count)))
			(i32.store8 (i32.add (local.get $at) (local.get $i)) (array.get_u $bytes (local.get $from) (local.get $i)))
			(local.set $i (i32.add (local.get $i) (i32.const 1)))
			(br $next))))

	;; Reads 16 structs over and over, whose types it has to check, or knows.
	(func (export "casts") (param $rounds i32) (result i32)
		(local $all (ref $any)) (local $i i32) (local $sum i32)
		(local.set $all (array.new_default $any (i32.const 16)))
		(loop $fill
			(array.set $any (local.get $all) (local.get $i) (struct.new $one (local.get $i)))
			(br_if $fill (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 16))))
		(local.set $i (i32.const 0))
		(loop $next
			(local.set $sum (i32.add (local.get $sum) (struct.get $one 0
				(ref.cast (ref null $one) (array.get $any (local.get $all) (i32.and (local.get $i) (i32.const 15)))))))
			(br_if $next (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (local.get $rounds))))
		(local.get $sum))
	(func (export "no_casts") (param $rounds i32) (result i32)
		(local $all (ref $ones)) (local $i i32) (local $sum i32)
		(local.set $all (array.new_default $ones (i32.const 16)))
		(loop $fill
			(array.set $ones (local.get $all) (local.get $i) (struct.new $one (local.get $i)))
			(br_if $fill (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (i32.const 16))))
		(local.set $i (i32.const 0))
		(loop $next
			(local.set $sum (i32.add (local.get $sum) (struct.get $one 0
				(array.get $ones (local.get $all) (i32.and (local.get $i) (i32.const 15))))))
			(br_if $next (i32.lt_u (local.tee $i (i32.add (local.get $i) (i32.const 1))) (local.get $rounds))))
		(local.get $sum))

	;; Copies this many bytes over and over, by the engine's own instructions.
	(func (export "array_copy") (param $rounds i32) (param $count i32) (result i32)
		(local $from (ref $bytes)) (local $to (ref $bytes))
		(local.set $from (array.new $bytes (i32.const 7) (local.get $count)))
		(local.set $to (array.new_default $bytes (local.get $count)))
		(loop $next
			(array.copy $bytes $bytes (local.get $to) (i32.const 0) (local.get $from) (i32.const 0) (local.get $count))
			(br_if $next (local.tee $rounds (i32.sub (local.get $rounds) (i32.const 1)))))
		(array.get_u $bytes (local.get $to) (i32.sub (local.get $count) (i32.const 1))))
	(func (export "memory_copy") (param $rounds i32) (param $count i32) (result i32)
		(loop $next
			(memory.copy (i32.const 131072) (i32.const 1024) (local.get $count))
			(br_if $next (local.tee $rounds (i32.sub (local.get $rounds) (i32.const 1)))))
		(i32.load8_u (i32.const 131072))))
