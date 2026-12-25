/**
 * Two Smithers flows over one set of actions.
 *
 * `Preview` detects, proposes and checks on the in-memory engine, so a dry run
 * leaves no trace on disk. `Apply` runs on the durable engine and parks between
 * its checks and its write. The gate registers a node approval whose digest is
 * the proposal digest, so the control plane itself refuses a decision made
 * about any other diff. No action decides an approval: `decide` is only called
 * by the approve and deny commands.
 */
import { Control, ControlLive, ControlRuntime, SqlControlRuntime } from "@smthrs/control"
import type * as ControlSchema from "@smthrs/control/ControlSchema"
import { Action, Crypto, DurableDeferred, Engine, Flow, FlowRuntime, Interpreter, Plan } from "@smthrs/flows"
import { NotificationQueue } from "@smthrs/notifications"
import { NodeRuntime } from "@smthrs/platform-node"
import { Registry } from "@smthrs/registry"
import * as Effect from "effect/Effect"
import * as Layer from "effect/Layer"
import * as Schedule from "effect/Schedule"
import * as Schema from "effect/Schema"
import { join } from "node:path"
import { blocks, quickChecks, stagedChecks } from "./checks.ts"
import { digestOfRequest, loadRequest, propose, type Settings, writeAll } from "./workspace.ts"

const Names = Schema.Record(Schema.String, Schema.String)
const SettingsSchema = Schema.Struct({
  root: Schema.String,
  inputs: Schema.Struct({ messages: Names, limits: Names, groups: Names }),
  waived: Schema.Array(Schema.String)
})
const Entry = Schema.Struct({ name: Schema.String, detail: Schema.String })
const Finding = Schema.Struct({
  name: Schema.String,
  site: Schema.Literals(["manifest", "lockfile", "producer", "variant", "exit-code", "check"]),
  path: Schema.String,
  detail: Schema.String
})
const Report = Schema.Struct({
  digest: Schema.String,
  findings: Schema.Array(Finding),
  blockers: Schema.Array(Entry),
  faults: Schema.Array(Schema.String),
  notes: Schema.Array(Schema.String),
  files: Schema.Array(Schema.String),
  diff: Schema.String
})
export type Report = typeof Report.Type
const Check = Schema.Struct({
  name: Schema.String,
  status: Schema.Literals(["passed", "failed", "missing", "waived"]),
  detail: Schema.String
})
const Previewed = Schema.Struct({ report: Report, checks: Schema.Array(Check) })
const Applied = Schema.Struct({ written: Schema.Array(Schema.String), remaining: Schema.Number })

export class Stale extends Schema.TaggedError<Stale>()("blood/wire-parity/Stale", { reason: Schema.String }) {
  override get message(): string {
    return `The tree no longer matches the proposal: ${this.reason}. Nothing was written. Request a new proposal.`
  }
}

export class ChecksFailed extends Schema.TaggedError<ChecksFailed>()("blood/wire-parity/ChecksFailed", {
  checks: Schema.Array(Check)
}) {
  override get message(): string {
    return `Nothing was written. ${this.checks.filter(blocks).map(({ detail, name, status }) => `${name} ${status}: ${detail}`).join("; ")}`
  }
}

const Detect = Action.make("blood/wire-parity/Detect", { payload: { settings: SettingsSchema }, success: Report })
const Preflight = Action.make("blood/wire-parity/Preflight", {
  payload: { settings: SettingsSchema, report: Report },
  success: Previewed
})
/** Runs before the gate and again after it, because a decision can take days. */
const Verify = Action.make("blood/wire-parity/Verify", {
  payload: { settings: SettingsSchema, digest: Schema.String, phase: Schema.Literals(["before approval", "after approval"]) },
  success: Schema.Array(Check),
  error: Schema.Union([Stale, ChecksFailed])
})
const Approve = Action.make("blood/wire-parity/Approve", {
  payload: { digest: Schema.String },
  success: Schema.String,
  error: Schema.Union([ControlRuntime.ApprovalPending, ControlRuntime.ApprovalDenied])
})
/** Safe to repeat: each file is written only from its approved base, and a file already holding its result is skipped. */
const Write = Action.make("blood/wire-parity/Write", {
  payload: { runId: Schema.String, digest: Schema.String },
  success: Schema.Array(Schema.String),
  error: Stale,
  tier: "irreversible",
  idempotencyKey: ({ digest, runId }) => `${runId}:${digest}`,
  implementationVersion: "1"
})
const Confirm = Action.make("blood/wire-parity/Confirm", {
  payload: { settings: SettingsSchema, written: Schema.Array(Schema.String) },
  success: Applied
})

const { Node } = Plan

export const Preview = Flow.make("blood/wire-parity/Preview", {
  payload: { settings: SettingsSchema },
  success: Previewed,
  body: ({ settings }) =>
    Detect.call({ settings }).pipe(Node.bindPlanned((report) => Preflight.call({ settings, report })))
})

export const Apply = Flow.make("blood/wire-parity/Apply", {
  payload: { runId: Schema.String, settings: SettingsSchema, digest: Schema.String },
  success: Applied,
  error: Schema.Union([Stale, ChecksFailed, ControlRuntime.ApprovalPending, ControlRuntime.ApprovalDenied]),
  body: ({ digest, runId, settings }) =>
    Verify.call({ settings, digest, phase: "before approval" }).pipe(
      Node.andThen(Approve.call({ digest })),
      Node.andThen(Verify.call({ settings, digest, phase: "after approval" })),
      Node.andThen(Write.call({ runId, digest })),
      Node.bindPlanned((written) => Confirm.call({ settings, written }))
    )
})

// ---------------------------------------------------------------------------
// Implementations
// ---------------------------------------------------------------------------

const reportOf = (settings: Settings): Report => {
  const { digest, plan } = propose(settings)
  return {
    digest,
    findings: plan.findings,
    blockers: plan.blockers,
    faults: plan.faults,
    notes: plan.notes,
    files: plan.changes.map(({ path }) => path),
    diff: plan.diff
  }
}

const detect = Detect.toLayer(({ settings }) => Effect.sync(() => reportOf(settings)))

const preflight = Preflight.toLayer(({ report, settings }) =>
  Effect.promise(async () => ({ report, checks: await quickChecks(settings, propose(settings).plan) }))
)

const verify = (state: string) =>
  Verify.toLayer(({ digest, settings }) =>
    Effect.gen(function*() {
      const now = propose(settings)
      if (now.digest !== digest) return yield* new Stale({ reason: `it now proposes ${now.digest}, not ${digest}` })
      const checks = yield* Effect.promise(() => stagedChecks(settings, now.plan, state))
      if (checks.some(blocks)) return yield* new ChecksFailed({ checks })
      return checks
    })
  )

const envelope: ControlSchema.Envelope = { capabilities: [], flows: [], budget: {} }

/** The one request a run can raise: write exactly the diff with this digest. */
const approvalTarget = (runId: string, digest: string): Extract<ControlSchema.ApprovalTarget, { readonly _tag: "Node" }> => ({
  _tag: "Node",
  runId: runId as ControlSchema.RunId,
  requestId: "write",
  digest,
  envelope
})

const decision = DurableDeferred.make("Approval/write", { success: Schema.Json })

const approve = Approve.toLayer(({ digest }) =>
  Effect.gen(function*() {
    const { executionId } = yield* FlowRuntime.FlowInstance
    const runtime = yield* ControlRuntime.ControlRuntime
    const read = Effect.orDie(runtime.registerApproval(approvalTarget(executionId, digest)))
    let token = yield* read
    if (token._tag === "Pending") {
      yield* FlowRuntime.annotateWaiting({ reason: "approval", token: "write" })
      yield* DurableDeferred.await(decision)
      // Being woken is not being approved.
      token = yield* read
    }
    return (yield* ControlRuntime.requireApproved(token)).tokenId
  })
)

const write = (state: string) =>
  Write.toLayer(
    ({ digest, runId }) =>
      Effect.try({
        try: () => {
          // The saved proposal, not a new one: after an interrupted write the
          // tree is half registered and would propose something else.
          const request = loadRequest(state, runId)
          if (digestOfRequest(request) !== digest) throw new Error("the saved request is not the one that was approved")
          return writeAll(request.settings.root, request.changes)
        },
        catch: (error) => new Stale({ reason: error instanceof Error ? error.message : String(error) })
      }),
    { implementationVersion: "1" }
  )

const confirm = Confirm.toLayer(({ settings, written }) =>
  Effect.sync(() => {
    const { blockers, findings } = propose(settings).plan
    const blocked = new Set(blockers.map(({ name }) => name))
    return { written, remaining: findings.filter(({ name }) => !blocked.has(name)).length }
  })
)

/** The dry run: no database, no state directory. */
export const preview = (settings: Settings) =>
  Preview.execute({ settings }).pipe(
    Effect.provide(
      Layer.mergeAll(detect, preflight, Interpreter.layer(Preview)).pipe(
        Layer.provideMerge(Action.layerImplementations),
        Layer.provideMerge(Engine.FlowEngine.layerMemory),
        Layer.provideMerge(Crypto.WebCrypto.layer)
      )
    )
  )

/** The durable engine and the control plane over one database under `state`. */
export const host = (state: string) => {
  const control = ControlLive.layer.pipe(
    Layer.provideMerge(
      Layer.mergeAll(
        // `local/operator` is the one identity the default approval authority accepts.
        SqlControlRuntime.layer({ flows: [], principal: { id: "local", kind: "operator" } }).pipe(Layer.orDie),
        NotificationQueue.layer,
        Registry.layerNoop()
      )
    )
  )
  const flows = Layer.mergeAll(verify(state), approve, write(state), confirm, Interpreter.layer(Apply)).pipe(
    Layer.provideMerge(Action.layerImplementations),
    Layer.provideMerge(control)
  )
  const engine = join(state, "engine")
  return NodeRuntime.layerHost({ filename: join(engine, "engine.db"), workspaceRoot: engine, owner: { hostId: "wire-parity" } }, flows)
}

// ---------------------------------------------------------------------------
// Driving a durable run
// ---------------------------------------------------------------------------

export const status = (runId: string) =>
  Effect.gen(function*() {
    const control = yield* Control.Control
    const listed = yield* control.list({ _tag: "runs", filters: { runId } })
    return listed._tag === "runs" ? listed.items[0]?.status : undefined
  })

/** Starts the run and returns once it has parked at the gate or stopped. */
export const start = (runId: string, settings: Settings, digest: string) =>
  Effect.gen(function*() {
    yield* Apply.execute({ runId, settings, digest }, { executionId: runId, discard: true })
    return yield* status(runId).pipe(
      Effect.repeat({
        until: (value) => value !== undefined && value !== "accepted" && value !== "running",
        schedule: Schedule.spaced(25)
      })
    )
  })

export const decide = (verdict: "approve" | "deny", runId: string, digest: string) =>
  Effect.gen(function*() {
    const control = yield* Control.Control
    return yield* control[verdict]({
      target: approvalTarget(runId, digest),
      scope: "once",
      idempotencyKey: `${verdict}:${runId}:${digest}` as ControlSchema.IdempotencyKey
    })
  })

/** Reads the recorded decision for a run that already asked for one. */
export const verdictOf = (runId: string, digest: string) =>
  Effect.gen(function*() {
    const runtime = yield* ControlRuntime.ControlRuntime
    return (yield* runtime.registerApproval(approvalTarget(runId, digest)))._tag
  })

/** Drives a parked or interrupted run to its end. A settled run answers with its recorded result. */
export const finish = (runId: string, settings: Settings, digest: string) =>
  Effect.gen(function*() {
    const at = yield* status(runId)
    // Resuming a failed run would reopen it and wait for work nobody does.
    if (at === "waiting-approval" || at === "running" || at === "parked") yield* Apply.resume(runId)
    return yield* Apply.execute({ runId, settings, digest }, { executionId: runId })
  })
