// What `tsc` has to accept and refuse of a package with async functions. It is compiled, not run.
import { load, type Api, type Result_Vec_lent_cases_Mark_Vec_lent_cases_Mark as Result, type U53, type Vec_lent_cases_Mark as Vec } from "tasks";

const { lent, types }: Api = await load();
const one: Vec = types.Vec_lent_cases_Mark.make([lent.Mark.new(1)]);
const other: Vec = types.Vec_lent_cases_Mark.make([]);
const signal: AbortSignal = AbortSignal.timeout(1000);

const list: Promise<Vec> = lent.either_async(one, other, true, signal);
const routed: Promise<Result> = lent.routed_async(await list, false);
const split = types.Result_Vec_lent_cases_Mark_Vec_lent_cases_Mark.split(await routed);
const sum: U53 = await lent.taken_async(split.fields._0, signal);
sum satisfies number;

// @ts-expect-error A controller is no signal.
void lent.taken_async(other, new AbortController());
// @ts-expect-error The answer is a promise.
const early: U53 = lent.taken_async(other);
void early;
// @ts-expect-error The synchronous function takes no signal.
void lent.taken(other, signal);
