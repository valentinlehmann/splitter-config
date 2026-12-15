import test from "node:test";
import assert from "node:assert/strict";
import { parse } from "../ui/status.js";
test("readback and per-output status", () => {
  const r = {
    count: 4,
    hdcp: "output: user mode on",
    status:
      "power on\r\nhdmi input 1: sync\r\nhdmi output 1: connect\r\noutput 1 hdcp: user mode on\r\noutput 1 stream: enable\r\noutput 2 stream: disable\r\n",
  };
  const s = parse(r);
  assert.equal(s.hdcp, "Off");
  assert.equal(s.input, "sync");
  assert.deepEqual(s.outputs[0], {
    n: 1,
    link: "connect",
    stream: "enable",
    hdcp: "Off",
  });
  assert.equal(s.outputs[1].stream, "disable");
  assert.equal(s.outputs[3].hdcp, "Unknown");
  assert.equal(parse({ ...r, hdcp: "output : user mode off" }).hdcp, "On");
  assert.equal(parse({ ...r, hdcp: "" }).hdcp, "Unknown");
});
