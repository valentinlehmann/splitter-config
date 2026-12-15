export function parse(reply) {
  const match = (pattern) => reply.status.match(pattern)?.[1]?.trim();
  const hdcp = (value) =>
    ({ on: "Off", off: "On" })[value?.toLowerCase()] ?? "Unknown";
  return {
    power: match(/^power (on|off)$/im) ?? "unknown",
    input: match(/^hdmi input 1: *(.+)$/im) ?? "unknown",
    hdcp: hdcp(reply.hdcp.match(/^output *: *user mode (on|off)$/im)?.[1]),
    outputs: Array.from({ length: reply.count }, (_, i) => {
      const n = i + 1;
      const get = (prefix) =>
        match(new RegExp("^" + prefix + " *(.+)$", "im"))?.toLowerCase();
      return {
        n,
        link: get("hdmi output " + n + ":"),
        stream: get("output " + n + " stream:"),
        hdcp: hdcp(get("output " + n + " hdcp: user mode")),
      };
    }),
  };
}
