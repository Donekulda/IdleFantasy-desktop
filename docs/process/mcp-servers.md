# MCP servers

[`.mcp.json`](../../.mcp.json) configures the MCP servers Claude Code starts for this project. The
[Compound Engineering](https://github.com/EveryInc/compound-engineering-plugin) plugin ships none of its own;
its skills use these two when they are connected.

| Server     | Used for                              | Variable           | Without a key                                  |
|------------|---------------------------------------|--------------------|------------------------------------------------|
| `context7` | Current library documentation         | `CONTEXT7_API_KEY` | Sends an empty key; not yet verified to work   |
| `github`   | Issues, pull requests, repository data | `GITHUB_MCP_PAT`  | Fails to connect; the `gh` CLI still works     |

## Set up the keys

1. Copy [`example.env`](../../example.env) to `.env` in the repository root. Git ignores `.env`.
2. Fill in the values. `example.env` says where to get each key and which token permissions to grant.
3. Export the variables in your shell and start Claude Code from the same shell. Claude Code does not read
   `.env` files by itself.

   ```sh
   set -a; source .env; set +a
   claude
   ```

4. Approve the project servers when Claude Code asks on first start.
5. Check the connection with `claude mcp list`.

A project server takes precedence over a user-level server of the same name, so this `context7` entry replaces
one you configured for yourself while you work in this repository.

Agents cannot read or edit `.env`; see [agent guardrails](agent-guardrails.md).
