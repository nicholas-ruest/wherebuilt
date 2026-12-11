import { readFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { describe, expect, it } from "vitest";

describe("frontier fixture separation", () => {
  it("keeps calibration and held-out queries disjoint", () => {
    const calibrationBytes = readFileSync("evidence/calibration-fixtures.json");
    const heldOutBytes = readFileSync("evidence/held-out-fixtures.json");
    const preregistration = JSON.parse(readFileSync("evidence/frontier-preregistration.json", "utf8")) as {
      selection_fixture_count: number;
      evaluation_fixture_count: number;
      fixture_sha256: { calibration: string; held_out: string };
      thresholds: Record<string, number>;
    };
    const calibration = JSON.parse(calibrationBytes.toString("utf8")) as Array<{ query: string }>;
    const heldOut = JSON.parse(heldOutBytes.toString("utf8")) as Array<{ query: string }>;
    expect(calibration).toHaveLength(preregistration.selection_fixture_count);
    expect(heldOut).toHaveLength(preregistration.evaluation_fixture_count);
    expect(createHash("sha256").update(calibrationBytes).digest("hex")).toBe(preregistration.fixture_sha256.calibration);
    expect(createHash("sha256").update(heldOutBytes).digest("hex")).toBe(preregistration.fixture_sha256.held_out);
    expect(preregistration.thresholds).toEqual({
      candidate_top3_recall_min: 0.85,
      top3_recall_gain_min: 0.15,
      canonical_link_mismatch_max: 0,
      stale_result_exposure_max: 0,
      replay_mismatch_max: 0,
      exact_fallback_rate_max: 0.45,
    });
    const calibrationQueries = new Set(calibration.map((item) => item.query));
    expect(heldOut.every((item) => !calibrationQueries.has(item.query))).toBe(true);
  });
});
