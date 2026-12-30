# The date, for Dekopon

Gives a [Dekopon](https://github.com/dekopon-agents/dekopon) agent the command `date`. It prints today's
date and time from the broker's clock, in any time zone, and counts calendar days back and forth, so the
agent doesn't have to guess.

## Install

The steps below use local files. For a managed broker, include
[`ghcr.io/dekopon-agents/provider-date` by digest](https://dekopon-agents.github.io/providers/ship/#install)
in your full provider set. Replace `providers:` with
`providerSet: {lockPath: providers.lock.yaml, storePath: store}` and run `dekopon-brokerd check`
with `--provider-set` and `--store`.

To add `date` to Dekopon's [starter](https://github.com/dekopon-agents/dekopon#try-it), run these steps
in the directory `render.py` made.

1. Download the plugin and check it.

   ```sh
   cd providers
   base=https://github.com/dekopon-agents/dekopon-provider-date/releases/latest/download
   curl -fsSLO "$base/date-provider.wasm"
   curl -fsSLO "$base/date-provider.wasm.sha256"
   chmod go-w date-provider.wasm
   shasum -a 256 -c date-provider.wasm.sha256
   cd ..
   ```

2. In `broker.yaml`, add this under `providers:`

   ```yaml
     - providers/date-provider.wasm
   ```

   and this under `capabilities:`, with its indentation.

   ```yaml
     date:
       constraints: {timeoutMs: 10000}
       capabilities:
         date.now: {}
   ```

3. Add this to `policies.cedar`. It lets `alice` use the command through the agent `starter`.

   ```cedar
   @id("starter-date")
   permit(principal == Dekopon::Principal::"alice",
          action == Dekopon::Action::"date.now",
          resource == Dekopon::Provider::"date")
   when { context has via && context.via == "dekopon-gatewayd"
        && context has agent && context.agent == "starter" };
   ```

4. In `catalog.yaml`, under `instructions`, replace “You can run one command:” with “You can run”.
   Replace the sentence starting “You have no other capabilities” with “You can also run `date`.
   Start with `date --help`. You have no authority of your own.”

5. Check the files.

   ```sh
   dekopon-brokerd check broker.yaml
   ```

   Start the broker and the gateway as the starter shows, then ask.

   ```sh
   dekopon-gatewayd fauxlack post --from alice --in dalice 'What day is it in Tokyo, and what was the date there two weeks ago?'
   ```

## What it leaves open

- It is as right as the clock of the machine the broker runs on.
- The time zone rules are inside the plugin. When a country changes its clocks, `date` is wrong there until
  you install a release with the new rules.

## Licence

[MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), as you choose.

Report a security hole
[privately, in the main repository](https://github.com/dekopon-agents/dekopon/security/advisories/new),
not in a public issue.
