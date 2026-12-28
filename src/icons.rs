//! Provider brand icons, vendored from CodexBar and embedded in the binary.
//!
//! The SVGs under `data/icons/providers/` are byte-for-byte copies of
//! `Sources/CodexBar/Resources/ProviderIcon-<slug>.svg` in
//! <https://github.com/steipete/CodexBar> (MIT, Copyright (c) 2026 Peter
//! Steinberger - see `THIRD_PARTY_LICENSES.md`); only the filename's
//! `ProviderIcon-` prefix is dropped.
//!
//! They are a mix of shapes: some are a single `fill="white"` path, others use
//! `currentColor`, strokes or gradients, and their viewBoxes differ. That does
//! not matter here, because the renderer applies the icon colour as a filter
//! over every pixel of the rasterised image, flattening whatever is inside to a
//! silhouette in the theme's foreground colour. See `window::glyph`.
//!
//! Embedding avoids an install step and a runtime file lookup for assets that
//! never change. The slug is the CodexBar provider id, which is also the id the
//! `codexbar` CLI reports in `ProviderPayload::provider`.
//!
//! The table below is generated: run `just update-icons` to re-vendor from
//! upstream and rewrite it. Do not hand-edit it, and in particular do not
//! hand-sort it - `provider_icon` bisects, so a mis-ordered entry silently
//! stops resolving.

// BEGIN GENERATED ICON TABLE
/// Every vendored icon, keyed by provider id. Sorted, so lookup can bisect.
const PROVIDER_ICONS: &[(&str, &[u8])] = &[
    ("abacus", include_bytes!("../data/icons/providers/abacus.svg")),
    ("abliteration", include_bytes!("../data/icons/providers/abliteration.svg")),
    ("aerostack", include_bytes!("../data/icons/providers/aerostack.svg")),
    ("aiand", include_bytes!("../data/icons/providers/aiand.svg")),
    ("aixy", include_bytes!("../data/icons/providers/aixy.svg")),
    ("alibaba", include_bytes!("../data/icons/providers/alibaba.svg")),
    ("amp", include_bytes!("../data/icons/providers/amp.svg")),
    ("antigravity", include_bytes!("../data/icons/providers/antigravity.svg")),
    ("atlascloud", include_bytes!("../data/icons/providers/atlascloud.svg")),
    ("augment", include_bytes!("../data/icons/providers/augment.svg")),
    ("bedrock", include_bytes!("../data/icons/providers/bedrock.svg")),
    ("bifrost", include_bytes!("../data/icons/providers/bifrost.svg")),
    ("chatbox", include_bytes!("../data/icons/providers/chatbox.svg")),
    ("chutes", include_bytes!("../data/icons/providers/chutes.svg")),
    ("claude", include_bytes!("../data/icons/providers/claude.svg")),
    ("claudeplatform", include_bytes!("../data/icons/providers/claudeplatform.svg")),
    ("clawrouter", include_bytes!("../data/icons/providers/clawrouter.svg")),
    ("clinepass", include_bytes!("../data/icons/providers/clinepass.svg")),
    ("codebuff", include_bytes!("../data/icons/providers/codebuff.svg")),
    ("coderabbit", include_bytes!("../data/icons/providers/coderabbit.svg")),
    ("codex", include_bytes!("../data/icons/providers/codex.svg")),
    ("commandcode", include_bytes!("../data/icons/providers/commandcode.svg")),
    ("copilot", include_bytes!("../data/icons/providers/copilot.svg")),
    ("cosmic", include_bytes!("../data/icons/providers/cosmic.svg")),
    ("cursor", include_bytes!("../data/icons/providers/cursor.svg")),
    ("deepgram", include_bytes!("../data/icons/providers/deepgram.svg")),
    ("deepinfra", include_bytes!("../data/icons/providers/deepinfra.svg")),
    ("deepseek", include_bytes!("../data/icons/providers/deepseek.svg")),
    ("devin", include_bytes!("../data/icons/providers/devin.svg")),
    ("devpass", include_bytes!("../data/icons/providers/devpass.svg")),
    ("doubao", include_bytes!("../data/icons/providers/doubao.svg")),
    ("elevenlabs", include_bytes!("../data/icons/providers/elevenlabs.svg")),
    ("exa", include_bytes!("../data/icons/providers/exa.svg")),
    ("factory", include_bytes!("../data/icons/providers/factory.svg")),
    ("fal", include_bytes!("../data/icons/providers/fal.svg")),
    ("fireworks", include_bytes!("../data/icons/providers/fireworks.svg")),
    ("flora", include_bytes!("../data/icons/providers/flora.svg")),
    ("futureagi", include_bytes!("../data/icons/providers/futureagi.svg")),
    ("gemini", include_bytes!("../data/icons/providers/gemini.svg")),
    ("gitkraken", include_bytes!("../data/icons/providers/gitkraken.svg")),
    ("googleaiultra", include_bytes!("../data/icons/providers/googleaiultra.svg")),
    ("googledeveloper", include_bytes!("../data/icons/providers/googledeveloper.svg")),
    ("grok", include_bytes!("../data/icons/providers/grok.svg")),
    ("groq", include_bytes!("../data/icons/providers/groq.svg")),
    ("helmcode", include_bytes!("../data/icons/providers/helmcode.svg")),
    ("higgsfield", include_bytes!("../data/icons/providers/higgsfield.svg")),
    ("huggingface", include_bytes!("../data/icons/providers/huggingface.svg")),
    ("hyper", include_bytes!("../data/icons/providers/hyper.svg")),
    ("ibmbob", include_bytes!("../data/icons/providers/ibmbob.svg")),
    ("jetbrains", include_bytes!("../data/icons/providers/jetbrains.svg")),
    ("kilo", include_bytes!("../data/icons/providers/kilo.svg")),
    ("kimi", include_bytes!("../data/icons/providers/kimi.svg")),
    ("kiro", include_bytes!("../data/icons/providers/kiro.svg")),
    ("langdock", include_bytes!("../data/icons/providers/langdock.svg")),
    ("linkup", include_bytes!("../data/icons/providers/linkup.svg")),
    ("litellm", include_bytes!("../data/icons/providers/litellm.svg")),
    ("lithosai", include_bytes!("../data/icons/providers/lithosai.svg")),
    ("llmman", include_bytes!("../data/icons/providers/llmman.svg")),
    ("llmproxy", include_bytes!("../data/icons/providers/llmproxy.svg")),
    ("longcat", include_bytes!("../data/icons/providers/longcat.svg")),
    ("lumo", include_bytes!("../data/icons/providers/lumo.svg")),
    ("manus", include_bytes!("../data/icons/providers/manus.svg")),
    ("meshy", include_bytes!("../data/icons/providers/meshy.svg")),
    ("mimo", include_bytes!("../data/icons/providers/mimo.svg")),
    ("minimax", include_bytes!("../data/icons/providers/minimax.svg")),
    ("mistral", include_bytes!("../data/icons/providers/mistral.svg")),
    ("morse", include_bytes!("../data/icons/providers/morse.svg")),
    ("munito", include_bytes!("../data/icons/providers/munito.svg")),
    ("muse", include_bytes!("../data/icons/providers/muse.svg")),
    ("museai", include_bytes!("../data/icons/providers/museai.svg")),
    ("neuralwatt", include_bytes!("../data/icons/providers/neuralwatt.svg")),
    ("notion", include_bytes!("../data/icons/providers/notion.svg")),
    ("nous", include_bytes!("../data/icons/providers/nous.svg")),
    ("ollama", include_bytes!("../data/icons/providers/ollama.svg")),
    ("opencode", include_bytes!("../data/icons/providers/opencode.svg")),
    ("opencodego", include_bytes!("../data/icons/providers/opencodego.svg")),
    ("opendesign", include_bytes!("../data/icons/providers/opendesign.svg")),
    ("openrouter", include_bytes!("../data/icons/providers/openrouter.svg")),
    ("parallel", include_bytes!("../data/icons/providers/parallel.svg")),
    ("perplexity", include_bytes!("../data/icons/providers/perplexity.svg")),
    ("pi", include_bytes!("../data/icons/providers/pi.svg")),
    ("poe", include_bytes!("../data/icons/providers/poe.svg")),
    ("qoder", include_bytes!("../data/icons/providers/qoder.svg")),
    ("qwencloud", include_bytes!("../data/icons/providers/qwencloud.svg")),
    ("raycast", include_bytes!("../data/icons/providers/raycast.svg")),
    ("replicate", include_bytes!("../data/icons/providers/replicate.svg")),
    ("sailresearch", include_bytes!("../data/icons/providers/sailresearch.svg")),
    ("sakana", include_bytes!("../data/icons/providers/sakana.svg")),
    ("siliconflow", include_bytes!("../data/icons/providers/siliconflow.svg")),
    ("sofya", include_bytes!("../data/icons/providers/sofya.svg")),
    ("soniox", include_bytes!("../data/icons/providers/soniox.svg")),
    ("stepfun", include_bytes!("../data/icons/providers/stepfun.svg")),
    ("sub2api", include_bytes!("../data/icons/providers/sub2api.svg")),
    ("synthetic", include_bytes!("../data/icons/providers/synthetic.svg")),
    ("t3chat", include_bytes!("../data/icons/providers/t3chat.svg")),
    ("tavily", include_bytes!("../data/icons/providers/tavily.svg")),
    ("tinyapi", include_bytes!("../data/icons/providers/tinyapi.svg")),
    ("traecn", include_bytes!("../data/icons/providers/traecn.svg")),
    ("tripo", include_bytes!("../data/icons/providers/tripo.svg")),
    ("trustedrouter", include_bytes!("../data/icons/providers/trustedrouter.svg")),
    ("typesafe", include_bytes!("../data/icons/providers/typesafe.svg")),
    ("v0", include_bytes!("../data/icons/providers/v0.svg")),
    ("venice", include_bytes!("../data/icons/providers/venice.svg")),
    ("vercel", include_bytes!("../data/icons/providers/vercel.svg")),
    ("vertexai", include_bytes!("../data/icons/providers/vertexai.svg")),
    ("warp", include_bytes!("../data/icons/providers/warp.svg")),
    ("wayfinder", include_bytes!("../data/icons/providers/wayfinder.svg")),
    ("windsurf", include_bytes!("../data/icons/providers/windsurf.svg")),
    ("workbuddy", include_bytes!("../data/icons/providers/workbuddy.svg")),
    ("xai", include_bytes!("../data/icons/providers/xai.svg")),
    ("xapi", include_bytes!("../data/icons/providers/xapi.svg")),
    ("xkiro", include_bytes!("../data/icons/providers/xkiro.svg")),
    ("zai", include_bytes!("../data/icons/providers/zai.svg")),
    ("zed", include_bytes!("../data/icons/providers/zed.svg")),
    ("zenmux", include_bytes!("../data/icons/providers/zenmux.svg")),
    ("zoommate", include_bytes!("../data/icons/providers/zoommate.svg")),
];
// END GENERATED ICON TABLE

/// The icon for a CLI provider id, or `None` when nothing is vendored for it.
///
/// CodexBar names its icon files after the same provider ids the CLI reports,
/// so this is a direct lookup; callers fall back to a text-only label rather
/// than drawing a placeholder.
pub fn provider_icon(provider: &str) -> Option<&'static [u8]> {
    PROVIDER_ICONS
        .binary_search_by_key(&provider, |(slug, _)| *slug)
        .ok()
        .map(|index| PROVIDER_ICONS[index].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_for_binary_search() {
        assert!(PROVIDER_ICONS.windows(2).all(|w| w[0].0 < w[1].0));
    }

    #[test]
    fn finds_the_providers_the_cli_reports() {
        // Every id seen in this repo's real-world CLI fixtures.
        for provider in ["codex", "claude", "antigravity"] {
            assert!(provider_icon(provider).is_some(), "missing icon for {provider}");
        }
        assert!(provider_icon("gemini").is_some());
        assert!(provider_icon("copilot").is_some());
    }

    #[test]
    fn unknown_provider_has_no_icon() {
        assert!(provider_icon("definitely-not-a-provider").is_none());
    }

    #[test]
    fn every_icon_is_a_non_empty_svg() {
        for (slug, bytes) in PROVIDER_ICONS {
            assert!(!bytes.is_empty(), "{slug} is empty");
            // Some carry an XML declaration or doctype ahead of the root tag.
            assert!(
                bytes.windows(4).any(|w| w == b"<svg"),
                "{slug} is not an SVG"
            );
        }
    }
}
