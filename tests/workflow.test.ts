import { readFileSync } from "node:fs";
import { describe, expect, it } from "vitest";

describe("publication workflow", () => {
  it("deploys Pages only after the fixed gate for the same SHA", () => {
    const workflow = readFileSync(".github/workflows/ci.yml", "utf8");
    expect(workflow).toContain("deploy-pages:");
    expect(workflow).toMatch(/deploy-pages:[\s\S]*needs: fixed-gate/);
    expect(workflow).toMatch(/Build exact validated revision[\s\S]*git rev-parse HEAD[\s\S]*GITHUB_SHA/);
    expect(workflow).not.toContain("cancel-in-progress: true");
  });
});
