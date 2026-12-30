import assert from "node:assert/strict";
import { load } from "courier";

const api = await load();
const { Queue } = api.courier;
const { bytes: lent } = api.types.Slice_u8;
const show = (bytes) => console.log(Buffer.from(bytes).toString("hex"));
const request = Uint8Array.of(0, 255, 17);

const queue = Queue.new();
assert(Queue.send(queue, api.borrowBytes(request)));
show(lent(Queue.view(queue)));
// Reading takes a borrow, so this one is unread. It keeps nobody from the queue, and has expired after.
const view = Queue.view(queue);
const owned = Queue.take(queue);
assert.throws(() => lent(view), (error) => error instanceof TypeError && !/moved handle/.test(error.message));
view[Symbol.dispose]();
show(api.types.Vec_u8.bytes(owned));
const empty = Queue.view(queue);
show(lent(empty));
empty[Symbol.dispose]();
owned[Symbol.dispose]();
queue[Symbol.dispose]();
