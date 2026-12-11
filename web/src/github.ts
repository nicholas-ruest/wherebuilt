import { Octokit } from "octokit";
import type { GithubPayload } from "./types";

export interface GithubTransport {
  repository(owner: string, repo: string): Promise<{
    full_name: string;
    html_url: string;
    description: string | null;
    language: string | null;
    updated_at: string | null;
    topics?: string[];
  }>;
  readme(owner: string, repo: string): Promise<string | null>;
}

class OctokitTransport implements GithubTransport {
  readonly #client = new Octokit({ userAgent: "wherebuilt/0.1.0" });

  async repository(owner: string, repo: string) {
    const { data } = await this.#client.rest.repos.get({ owner, repo });
    return {
      full_name: data.full_name,
      html_url: data.html_url,
      description: data.description,
      language: data.language,
      updated_at: data.updated_at,
      topics: data.topics ?? [],
    };
  }

  async readme(owner: string, repo: string): Promise<string | null> {
    try {
      const { data } = await this.#client.rest.repos.getReadme({
        owner,
        repo,
        mediaType: { format: "raw" },
      });
      const raw: unknown = data;
      return typeof raw === "string" ? raw.slice(0, 32_000) : null;
    } catch (error: unknown) {
      if (statusOf(error) === 404) return null;
      throw error;
    }
  }
}

export async function fetchPublicRepository(
  value: string,
  transport: GithubTransport = new OctokitTransport(),
): Promise<GithubPayload> {
  const parsed = parseRepository(value);
  const repository = await transport.repository(parsed.owner, parsed.repo);
  if (!repository.updated_at) throw new Error("GitHub returned no repository update timestamp.");
  const readme = await transport.readme(parsed.owner, parsed.repo);
  return {
    full_name: repository.full_name,
    html_url: repository.html_url,
    description: repository.description,
    language: repository.language,
    updated_at: repository.updated_at,
    readme,
    topics: repository.topics ?? [],
  };
}

export function githubError(error: unknown): string {
  const status = statusOf(error);
  if (status === 404) return "GitHub could not find that public repository.";
  if (status === 403) return "GitHub rejected the anonymous request, usually because its rate limit was reached.";
  if (error instanceof Error) return error.message;
  return "GitHub import failed for an unknown reason.";
}

function parseRepository(value: string): { owner: string; repo: string } {
  const trimmed = value.trim().replace(/^https:\/\/github\.com\//, "").replace(/\.git$/, "");
  const parts = trimmed.split("/").filter(Boolean);
  if (parts.length !== 2 || parts.some((part) => !/^[A-Za-z0-9_.-]{1,100}$/.test(part))) {
    throw new Error("Enter a public repository as owner/name or a github.com URL.");
  }
  const owner = parts[0];
  const repo = parts[1];
  if (!owner || !repo) throw new Error("Repository owner and name are required.");
  return { owner, repo };
}

function statusOf(error: unknown): number | null {
  if (typeof error !== "object" || error === null || !("status" in error)) return null;
  const value = error.status;
  return typeof value === "number" ? value : null;
}
