import { describe, expect, it } from "vitest";
import { fetchPublicRepository, githubError, type GithubTransport } from "../web/src/github";

const success: GithubTransport = {
  async repository() {
    return {
      full_name: "nicholas-ruest/worldgraph",
      html_url: "https://github.com/nicholas-ruest/worldgraph",
      description: "Environmental digital twin",
      language: "Rust",
      updated_at: "2026-12-10T12:00:00Z",
      topics: ["rust", "provenance"],
    };
  },
  async readme() {
    return "# WorldGraph";
  },
};

describe("GitHub Octokit transport boundary", () => {
  it("maps a successful public repository response into the Rust connector contract", async () => {
    const result = await fetchPublicRepository("nicholas-ruest/worldgraph", success);
    expect(result.full_name).toBe("nicholas-ruest/worldgraph");
    expect(result.readme).toContain("WorldGraph");
    expect(result.topics).toEqual(["rust", "provenance"]);
  });

  it("accepts a canonical github.com URL", async () => {
    const result = await fetchPublicRepository("https://github.com/nicholas-ruest/worldgraph", success);
    expect(result.html_url).toMatch(/^https:\/\/github\.com\//);
  });

  it("rejects an ambiguous repository reference before network transport", async () => {
    await expect(fetchPublicRepository("worldgraph", success)).rejects.toThrow("owner/name");
  });

  it("turns rate-limit and not-found statuses into actionable recovery messages", () => {
    expect(githubError({ status: 403 })).toContain("rate limit");
    expect(githubError({ status: 404 })).toContain("could not find");
  });
});
