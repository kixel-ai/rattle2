import courier


def refused(call):
    try:
        call()
    except courier.BorrowError:
        return
    raise AssertionError("the call should have failed")


queue = courier.Queue.new()
assert queue.send(courier.Bytes.view(bytes.fromhex("00ff11")))
view = queue.view()
with view.read() as held:
    refused(queue.take)
    refused(queue.free)
    print(held.hex())
owned = queue.take()
refused(view.copy)
print(owned.copy().hex())
print(queue.view().copy().hex())
queue.free()
owned.free()
