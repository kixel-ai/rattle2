import Wasm
import Spec
import Cases

def main : IO Unit := check "varint.wasm" Wasm.bytes [("value", Spec.value), ("rest", Spec.rest)]
