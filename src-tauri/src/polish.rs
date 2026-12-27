use regex::Regex;
use std::sync::{Mutex, OnceLock};
use std::time::SystemTime;

struct PolishPatterns {
    leading_filler: Regex,
    mid_filler: Regex,
    leading_punct: Regex,
    dup_punct: Regex,
    mixed_end_punct: Regex,
    premature_period: Regex,
    incomplete_period: Regex,
    weak_after_comma: Regex,
    weak_before_comma: Regex,
    subject_comma: Regex,
    cancel_tail: Regex,
    num_correction: Regex,
    clause_correction: Regex,
    ordinal_split: Regex,
    letter_redup_r: Regex,
    letter_between_r: Regex,
    letter_between_other: Regex,
    spaced_letters: Regex,
    cjk_latin: Regex,
    latin_cjk: Regex,
    multi_space: Regex,
    canonical_terms: Vec<(Regex, &'static str)>,
    cjk_context_terms: Vec<(Regex, &'static str)>,
}

fn patterns() -> &'static PolishPatterns {
    static PATS: OnceLock<PolishPatterns> = OnceLock::new();
    PATS.get_or_init(|| PolishPatterns {
        leading_filler: Regex::new(
            r"^(?:(?:呃+|嗯+|啊+|哦+|那个|就是说|然后呢|然后的话|然后就是|那个就是|的话就是|就是的话|怎么说呢|怎么说|其实吧|对吧就是)[，,、\s]*)+",
        )
        .unwrap(),
        mid_filler: Regex::new(
            r"([，,。！？!?；;]\s*)(?:(?:呃+|嗯+|啊+|那个|就是说|然后的话|的话就是|就是的话|怎么说呢)[，,、\s]+)+",
        )
        .unwrap(),
        leading_punct: Regex::new(r"^[，,、；;：:]+\s*").unwrap(),
        dup_punct: Regex::new(r"([，,。！？!?；;])+").unwrap(),
        mixed_end_punct: Regex::new(r"([！？!?])[，,。]+").unwrap(),
        premature_period: Regex::new(
            r"。((?:但是|不过|可是|因为|所以|而且|并且|或者|以及|还有|然后|否则|不然|同时))",
        )
        .unwrap(),
        incomplete_period: Regex::new(
            r"((?:怎么|如何)(?:去|来)|(?:你|我|他|她|它|我们|你们|他们|是)(?:怎么|如何)|把|被)[。]\s*([\p{Han}A-Za-z0-9])",
        )
        .unwrap(),
        weak_after_comma: Regex::new(
            r"(的|地|得|把|被|给|向|对|跟|和|与|从|在|一个|这个|那个|这种|那种|每个|很多|非常|比较|特别|有点|一直|已经|正在|还是|或者|并且|而且|但是|不过|可是|因为|所以|如果|虽然|只要|既然|然后|另外|还有|主要|基本|现在|其实|比如)[，,、]\s*([\p{Han}A-Za-z0-9])",
        )
        .unwrap(),
        weak_before_comma: Regex::new(
            r"[，,、]\s*(的话|的时候|之后|之前|以后|以前|里面|上面|下面|左右)",
        )
        .unwrap(),
        subject_comma: Regex::new(
            r"(^|[，,。！？!?；;\s])(我|你|他|她|它|我们|你们|他们|大家)[，,、]\s*([\p{Han}])",
        )
        .unwrap(),
        cancel_tail: Regex::new(
            r"(?:^|[，,。！？!?\s])(?:算了不用了|算了别发了|算了取消|取消输入|这段不要了|刚才那句不要|重说吧)[。！!]?$",
        )
        .unwrap(),
        num_correction: Regex::new(
            r"([一二三四五六七八九十百千万两\d]+[点分秒天号月年个次倍元块万千百%％]?)\s*[，,、]\s*(?:哦|啊|呃|嗯)?(?:不对|说错了|讲错了|打错了|搞错了|记错了|口误)(?:是|应该是)?\s*[，,、]?\s*([一二三四五六七八九十百千万两\d]+[点分秒天号月年个次倍元块万千百%％]?)",
        )
        .unwrap(),
        clause_correction: Regex::new(
            r"(^|[，,。！？!?；;])[^，,。！？!?；;]{1,16}[，,、]\s*(?:不对|说错了|打错了|搞错了|重说一下|重新说|算了改成)\s*[，,、]\s*",
        )
        .unwrap(),
        ordinal_split: Regex::new(
            r"[，,。；;\s]*第([一二三四五六七八九])(点|条|项)?(?:的话|呢)?(?:就是)?[，,、：:\s]*",
        )
        .unwrap(),
        letter_redup_r: Regex::new(
            r"(^|[^A-Za-z])([A-Z]{1,3})\s*[啊阿]\s*([A-Z]{1,3})\s*[啊阿]($|[^A-Za-z])",
        )
        .unwrap(),
        letter_between_r: Regex::new(r"(^|[^A-Za-z])([A-Z])\s*[啊阿]\s*([A-Z])($|[^A-Za-z])")
            .unwrap(),
        letter_between_other: Regex::new(
            r"(^|[^A-Za-z])([A-Z]{1,2})\s*([必比西哦欧艾])\s*([A-Z]{1,2})($|[^A-Za-z])",
        )
        .unwrap(),
        spaced_letters: Regex::new(r"(^|[^A-Za-z])((?:[A-Z]\s+){1,12}[A-Z])($|[^A-Za-z])").unwrap(),
        cjk_latin: Regex::new(r"([\p{Han}])([A-Za-z0-9])").unwrap(),
        latin_cjk: Regex::new(r"([A-Za-z0-9])([\p{Han}])").unwrap(),
        multi_space: Regex::new(r"[ \t]{2,}").unwrap(),
        canonical_terms: vec![
            (Regex::new(r"(?i)\bsay\s*ink\b").unwrap(), "Sayink"),
            (Regex::new(r"(?i)\btype\s*script\b").unwrap(), "TypeScript"),
            (Regex::new(r"(?i)\bjava\s*script\b").unwrap(), "JavaScript"),
            (Regex::new(r"(?i)\bpython\b").unwrap(), "Python"),
            (Regex::new(r"(?i)\bnext\.?\s*js\b").unwrap(), "Next.js"),
            (Regex::new(r"(?i)\bnode\.?\s*js\b").unwrap(), "Node.js"),
            (Regex::new(r"(?i)\b(?:git|gd)\s*hub\b").unwrap(), "GitHub"),
            (Regex::new(r"(?i)\bchat\s*gpt\b").unwrap(), "ChatGPT"),
            (Regex::new(r"(?i)\bopen\s*ai\b").unwrap(), "OpenAI"),
            (Regex::new(r"(?i)\bclaude\b").unwrap(), "Claude"),
            (Regex::new(r"(?i)\bgemini\b").unwrap(), "Gemini"),
            (Regex::new(r"(?i)\bdeep\s*seek\b").unwrap(), "DeepSeek"),
            (Regex::new(r"(?i)\bollama\b").unwrap(), "Ollama"),
            (Regex::new(r"(?i)\bvs\s*code\b").unwrap(), "VS Code"),
            (Regex::new(r"(?i)\btauri\b").unwrap(), "Tauri"),
            (Regex::new(r"(?i)\bmac\s*os\b").unwrap(), "macOS"),
            (Regex::new(r"(?i)\bmac\s*book\b").unwrap(), "MacBook"),
            (Regex::new(r"(?i)\bi\s*phone\b").unwrap(), "iPhone"),
            (Regex::new(r"(?i)\bi\s*pad\b").unwrap(), "iPad"),
            (Regex::new(r"(?i)\bios\b").unwrap(), "iOS"),
            (Regex::new(r"(?i)\bhot\s*words+").unwrap(), "hotwords"),
            (Regex::new(r"(?i)\bapi\s*(?:key|ik+|kr|k)\b").unwrap(), "API Key"),
            (Regex::new(r"(纯|用|写|换|切|转|学)\s*(?i)(?:ras|rat|rast)\b").unwrap(), "${1} Rust"),
            (Regex::new(r"(?i)\b(?:ras|rat|rast)\s*(架构|代码|语言|项目|重写|版|引擎)").unwrap(), "Rust $1"),
            (Regex::new(r"(上传到|发到|放到|推到|在)(我的|你的)?\s*(?i)(?:get\s*up|getth)\b").unwrap(), "$1$2 GitHub"),
            (Regex::new(r"(?i)\bword\s*(文档|文件|表格|格式)").unwrap(), "Word $1"),
            (Regex::new(r"(?i)\bexcel\b").unwrap(), "Excel"),
            (Regex::new(r"(?i)\bppt\b").unwrap(), "PPT"),
            (Regex::new(r"(?i)\bpdf\b").unwrap(), "PDF"),
            (Regex::new(r"(?i)\bjson\b").unwrap(), "JSON"),
            (Regex::new(r"(?i)\bsql\b").unwrap(), "SQL"),
            (Regex::new(r"(?i)\bhttp\b").unwrap(), "HTTP"),
            (Regex::new(r"(?i)\bhttps\b").unwrap(), "HTTPS"),
            (Regex::new(r"(?i)\burl\b").unwrap(), "URL"),
            (Regex::new(r"(?i)\bwi-?fi\b").unwrap(), "Wi-Fi"),
            (Regex::new(r"(?i)\bvalorant\b").unwrap(), "Valorant"),
            (Regex::new(r"(?i)\bapi\b").unwrap(), "API"),
            (Regex::new(r"(?i)\bui\b").unwrap(), "UI"),
            (Regex::new(r"(?i)\bux\b").unwrap(), "UX"),
            (Regex::new(r"(?i)\bgpu\b").unwrap(), "GPU"),
            (Regex::new(r"(?i)\bcpu\b").unwrap(), "CPU"),
            (Regex::new(r"(?i)\bram\b").unwrap(), "RAM"),
            (Regex::new(r"(?i)\bfps\b").unwrap(), "FPS"),
            (Regex::new(r"(?i)\bai\b").unwrap(), "AI"),
            (Regex::new(r"(?i)\bcs2\b").unwrap(), "CS2"),
        ],
        // Ambiguous common English words: capitalize ONLY in CJK/code-switching speech, never in pure English sentences!
        cjk_context_terms: vec![
            (Regex::new(r"(?i)\breact\b").unwrap(), "React"),
            (Regex::new(r"(?i)\bcursor\b").unwrap(), "Cursor"),
            (Regex::new(r"(?i)\bdocker\b").unwrap(), "Docker"),
            (Regex::new(r"(?i)\bwindows\b").unwrap(), "Windows"),
            (Regex::new(r"(?i)\brust\b").unwrap(), "Rust"),
            (Regex::new(r"(?i)\blol\b").unwrap(), "LOL"),
        ],
    })
}

const HOMOPHONE_FIXES: &[(&str, &str)] = &[
    ("提示此", "提示词"),
    ("剪贴版", "剪贴板"),
    ("街巴", "结巴"),
    ("悠悠远程", "UU 远程"),
    ("麦克电脑", "Mac 电脑"),
    ("艾键", "Alt 键"),
    ("开卖延迟", "开麦延迟"),
    ("清装模式", "轻装模式"),
    ("青装模式", "轻装模式"),
    ("奥拉马", "Ollama"),
    ("欧拉玛", "Ollama"),
    ("吉特哈布", "GitHub"),
    ("查特GPT", "ChatGPT"),
    ("Chat GPT", "ChatGPT"),
    ("迪普西克", "DeepSeek"),
    ("维斯寇", "VS Code"),
    ("麦可风", "麦克风"),
    ("conttrol", "Ctrl"),
    ("cttrol", "Ctrl"),
];

const PHRASE_STUTTERS: &[&str] = &[
    "就是", "然后", "这个", "那个", "因为", "所以", "但是", "如果", "其实", "可能", "应该",
    "比如", "或者", "还有", "觉得", "感觉", "需要", "想要", "我们", "你们", "他们",
];

fn is_cjk(c: char) -> bool {
    ('\u{4e00}'..='\u{9fff}').contains(&c)
}

/// Deduplicate 3+ repeated CJK chars ("我我我想" -> "我想", excluding laughter 哈/嘿/呵/嘻)
/// and safe 2-char starter pronoun/connector stutters ("我我觉得" -> "我觉得").
fn dedup_char_stutters(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if is_cjk(c) && !matches!(c, '哈' | '嘿' | '呵' | '嘻') {
            let mut run = 1;
            while i + run < chars.len() && chars[i + run] == c {
                run += 1;
            }
            if run >= 3 {
                out.push(c);
                i += run;
                continue;
            }
            if run == 2
                && matches!(c, '我' | '你' | '他' | '她' | '它' | '这' | '那' | '因' | '所' | '但')
                && (i == 0
                    || matches!(
                        chars[i - 1],
                        '，' | ',' | '。' | '！' | '？' | '!' | '?' | '；' | ';' | ' '
                    ))
                && i + 2 < chars.len()
                && is_cjk(chars[i + 2])
            {
                out.push(c);
                i += 2;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    out
}

/// Deduplicate repeated 2-char hesitation phrases across punctuation ("就是，就是" -> "就是", "然后。然后" -> "然后").
fn dedup_phrase_stutters(mut text: String) -> String {
    for phrase in PHRASE_STUTTERS {
        let pat = format!(
            "{}(?:[，,、。；;\\s]*{})+",
            regex::escape(phrase),
            regex::escape(phrase)
        );
        if text.contains(phrase) {
            if let Ok(re) = Regex::new(&pat) {
                text = re.replace_all(&text, *phrase).into_owned();
            }
        }
    }
    text
}

fn fix_choppy_punctuation(text: &str, p: &PolishPatterns) -> String {
    let s = p.incomplete_period.replace_all(text, "$1$2");
    let s = p.premature_period.replace_all(&s, "，$1");
    let s = p.weak_before_comma.replace_all(&s, "$1");
    let s = p.weak_after_comma.replace_all(&s, "$1$2");
    let s = p.subject_comma.replace_all(&s, "$1$2$3");

    let parts: Vec<&str> = s.split('，').collect();
    if parts.len() < 3 {
        return s.into_owned();
    }

    let mut merged: Vec<String> = vec![parts[0].to_string()];
    for idx in 1..parts.len() {
        let seg = parts[idx];
        let prev = merged.last().unwrap();
        let prev_clean = prev.trim_end_matches(['。', '！', '？', '!', '?', '；', ';', '：', ':']);
        let seg_clean = seg.trim_end_matches(['。', '！', '？', '!', '?', '；', ';', '：', ':']);
        let prev_has_end = prev
            .chars()
            .any(|c| matches!(c, '。' | '！' | '？' | '!' | '?' | '；' | ';' | '：' | ':' | '\n'));
        let prev_len = prev_clean.chars().count();
        let seg_len = seg_clean.chars().count();
        let raw_prev_len = parts[idx - 1]
            .trim_end_matches(['。', '！', '？', '!', '?'])
            .chars()
            .count();

        let is_short_mid = seg_len <= 2 && idx < parts.len() - 1;
        let is_tiny_pair = prev_len <= 2 && seg_len <= 4;
        let is_after_tiny_mid = prev_len <= 7 && raw_prev_len <= 2 && seg_len <= 5;
        if !prev_has_end && (is_short_mid || is_tiny_pair || is_after_tiny_mid) {
            merged.last_mut().unwrap().push_str(seg);
        } else {
            merged.push(seg.to_string());
        }
    }
    merged.join("，")
}

fn apply_auto_list(text: &str, p: &PolishPatterns) -> String {
    let matches: Vec<_> = p.ordinal_split.captures_iter(text).collect();
    if matches.len() < 2 {
        return text.to_string();
    }
    let ord_num = |s: &str| -> u32 {
        match s {
            "一" => 1,
            "二" => 2,
            "三" => 3,
            "四" => 4,
            "五" => 5,
            "六" => 6,
            "七" => 7,
            "八" => 8,
            "九" => 9,
            _ => 0,
        }
    };
    let nums: Vec<u32> = matches.iter().map(|c| ord_num(&c[1])).collect();
    if nums[0] != 1 || nums[1] != 2 {
        return text.to_string();
    }

    // Guard against ordinary ordinal nouns/classifiers ("第一次去，第二天回来", "第一名/第一章/第一步/第一个人")
    const ORDINAL_NOUN_PREFIXES: &[&str] = &[
        "次", "天", "年", "月", "周", "星期", "日", "号", "名", "章", "节", "课", "页", "行",
        "列", "步", "版", "期", "季", "轮", "批", "代", "层", "楼", "位", "个", "家", "种", "类",
        "波", "场", "局", "集", "卷", "册", "篇", "段", "部分", "阶段", "季度", "时间", "印象",
        "反应", "感觉", "顺位", "梯队", "人称", "视角",
    ];
    for cap in &matches {
        if cap.get(2).is_none() {
            let tail = &text[cap.get(0).unwrap().end()..];
            if ORDINAL_NOUN_PREFIXES.iter().any(|pre| tail.starts_with(pre)) {
                return text.to_string();
            }
        }
    }

    let first_start = matches[0].get(0).unwrap().start();
    let prefix = text[..first_start].trim_end_matches(['，', ',', '、', '：', ':', '；', ';', ' ']);
    let mut lines: Vec<String> = Vec::new();
    if !prefix.is_empty() {
        if prefix.ends_with(['。', '？', '！', '：', ':']) {
            lines.push(prefix.to_string());
        } else {
            lines.push(format!("{prefix}："));
        }
    }
    for (idx, cap) in matches.iter().enumerate() {
        let seg_start = cap.get(0).unwrap().end();
        let seg_end = if idx + 1 < matches.len() {
            matches[idx + 1].get(0).unwrap().start()
        } else {
            text.len()
        };
        let raw_body = text[seg_start..seg_end]
            .trim()
            .trim_end_matches(['，', ',', '、', '；', ';', ' ']);
        let body = p.leading_filler.replace(raw_body, "").trim().to_string();
        if !body.is_empty() {
            lines.push(format!("{}. {body}", nums[idx]));
        }
    }
    if lines.len() >= 2 {
        lines.join("\n")
    } else {
        text.to_string()
    }
}

fn repair_spelled_letters(input: &str, p: &PolishPatterns) -> String {
    let mut text = p
        .spaced_letters
        .replace_all(input, |caps: &regex::Captures| {
            let compact: String = caps[2].chars().filter(|c| !c.is_whitespace()).collect();
            format!("{}{}{}", &caps[1], compact, &caps[3])
        })
        .into_owned();

    // Reduplicated spelled-R recovery ("BA 啊 BA 啊" -> "BARBAR"), never touching "OK啊" / "AI啊"!
    text = p
        .letter_redup_r
        .replace_all(&text, |caps: &regex::Captures| {
            let a = &caps[2];
            let b = &caps[3];
            if a == b && !matches!(a, "OK" | "AI" | "UI" | "HI" | "NO" | "OH" | "HA" | "YO") {
                format!("{}{}R{}R{}", &caps[1], a, b, &caps[4])
            } else {
                caps[0].to_string()
            }
        })
        .into_owned();

    let map_slip = |s: &str| -> &'static str {
        match s {
            "必" | "比" => "B",
            "西" => "C",
            "哦" | "欧" => "O",
            "艾" => "I",
            _ => "",
        }
    };
    for _ in 0..2 {
        text = p
            .letter_between_r
            .replace_all(&text, "${1}${2}R${3}${4}")
            .into_owned();
        text = p
            .letter_between_other
            .replace_all(&text, |caps: &regex::Captures| {
                format!(
                    "{}{}{}{}{}",
                    &caps[1],
                    &caps[2],
                    map_slip(&caps[3]),
                    &caps[4],
                    &caps[5]
                )
            })
            .into_owned();
    }
    p.spaced_letters
        .replace_all(&text, |caps: &regex::Captures| {
            let compact: String = caps[2].chars().filter(|c| !c.is_whitespace()).collect();
            format!("{}{}{}", &caps[1], compact, &caps[3])
        })
        .into_owned()
}

fn load_custom_hotwords() -> Vec<(String, String)> {
    static CACHE: OnceLock<Mutex<(Option<SystemTime>, Vec<(String, String)>)>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new((None, Vec::new())));

    let path = crate::config::resolve_user_file("hotwords.txt");

    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut guard = cache.lock().unwrap();
    if mtime == guard.0 {
        return guard.1.clone();
    }
    let mut pairs = Vec::new();
    if let Ok(content) = std::fs::read_to_string(&path) {
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((src, dst)) = line.split_once('=') {
                let s = src.trim();
                let d = dst.trim();
                if !s.is_empty() && !d.is_empty() {
                    pairs.push((s.to_string(), d.to_string()));
                }
            }
        }
    }
    guard.0 = mtime;
    guard.1 = pairs.clone();
    pairs
}

/// Sub-0.05ms pure-Rust spoken-Chinese fluency, self-correction & bilingual polish engine.
pub fn polish_spoken_text(raw: &str, lang: &str) -> String {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return String::new();
    }
    let p = patterns();

    if lang == "zh" || lang == "yue" {
        if p.cancel_tail.is_match(&text) {
            return String::new();
        }
        let mut cleaned = p.leading_filler.replace(&text, "").into_owned();
        cleaned = p.mid_filler.replace_all(&cleaned, "$1").into_owned();
        cleaned = dedup_char_stutters(&cleaned);
        cleaned = dedup_phrase_stutters(cleaned);
        cleaned = p.num_correction.replace_all(&cleaned, "$2").into_owned();
        cleaned = p.clause_correction.replace_all(&cleaned, "$1").into_owned();
        if cleaned.trim().is_empty() {
            return String::new();
        }
        cleaned = fix_choppy_punctuation(&cleaned, p);
        cleaned = p.leading_punct.replace(&cleaned, "").into_owned();
        cleaned = p.mixed_end_punct.replace_all(&cleaned, "$1").into_owned();
        cleaned = p.dup_punct.replace_all(&cleaned, "$1").into_owned();
        cleaned = apply_auto_list(&cleaned, p);
        if !cleaned.trim().is_empty() {
            text = cleaned.trim().to_string();
        }
    }

    for (src, dst) in HOMOPHONE_FIXES {
        if text.contains(src) {
            text = text.replace(src, dst);
        }
    }

    text = repair_spelled_letters(&text, p);

    // Clean CJK-Latin spacing BEFORE canonical term casing
    text = p.cjk_latin.replace_all(&text, "$1 $2").into_owned();
    text = p.latin_cjk.replace_all(&text, "$1 $2").into_owned();

    for (re, repl) in &p.canonical_terms {
        text = re.replace_all(&text, *repl).into_owned();
    }
    if lang != "en" && text.chars().any(is_cjk) {
        for (re, repl) in &p.cjk_context_terms {
            text = re.replace_all(&text, *repl).into_owned();
        }
    }

    for (src, dst) in load_custom_hotwords() {
        if text.contains(&src) {
            text = text.replace(&src, &dst);
        }
    }

    text = p.multi_space.replace_all(&text, " ").into_owned();
    text.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fluency_and_commas() {
        assert_eq!(
            polish_spoken_text("呃，然后就是，我一句话还没有说完。但是，你中间，分了，很多逗号。", "zh"),
            "我一句话还没有说完，但是你中间分了很多逗号。"
        );
        assert_eq!(
            polish_spoken_text("你是怎么去。语音转文字的。", "zh"),
            "你是怎么去语音转文字的。"
        );
        assert_eq!(
            polish_spoken_text("明天三点，不对，四点开会，慢慢来，试试看。", "zh"),
            "明天四点开会，慢慢来，试试看。"
        );
        assert_eq!(polish_spoken_text("刚才那段说乱了，这段不要了。", "zh"), "");
    }

    #[test]
    fn test_spelled_letters_and_homophones() {
        assert_eq!(
            polish_spoken_text("BA 啊 BA 啊这个怎么读啊？", "zh"),
            "BARBAR 这个怎么读啊？"
        );
        assert_eq!(
            polish_spoken_text("A 必 C 和 S A Y I N K", "zh"),
            "ABC 和 Sayink"
        );
        assert_eq!(
            polish_spoken_text("然后。然后我用悠悠远程连麦克电脑，有点街巴。", "zh"),
            "然后我用 UU 远程连 Mac 电脑，有点结巴。"
        );
        assert_eq!(polish_spoken_text("好啊，明天见。", "zh"), "好啊，明天见。");
        assert_eq!(
            polish_spoken_text("用 open AI 的 APIK 和纯 rat 架构上传到我的 get up。", "zh"),
            "用 OpenAI 的 API Key 和纯 Rust 架构上传到我的 GitHub。"
        );
    }

    #[test]
    fn test_auto_list() {
        assert_eq!(
            polish_spoken_text("第一把延迟降下来，第二把内存控制住，第三把准确率拉满，第四的话就是优化口语纠正。", "zh"),
            "1. 把延迟降下来\n2. 把内存控制住\n3. 把准确率拉满\n4. 优化口语纠正。"
        );
    }

    #[test]
    fn test_no_false_positives_on_natural_speech() {
        // 1) English acronyms followed by Chinese modal particle "啊" must NEVER turn into "...R"
        assert_eq!(polish_spoken_text("OK啊，好的。", "zh"), "OK 啊，好的。");
        assert_eq!(
            polish_spoken_text("这个AI啊真的很强，UI啊也好看，PPT啊都能做。", "zh"),
            "这个 AI 啊真的很强，UI 啊也好看，PPT 啊都能做。"
        );
        assert_eq!(
            polish_spoken_text("这个AI啊API很强。", "zh"),
            "这个 AI 啊 API 很强。"
        );

        // 2) Legitimate sentence-ending periods must NEVER be deleted
        assert_eq!(
            polish_spoken_text("我明天去。他说不用了。", "zh"),
            "我明天去。他说不用了。"
        );
        assert_eq!(
            polish_spoken_text("可以。我们走吧。", "zh"),
            "可以。我们走吧。"
        );
        assert_eq!(
            polish_spoken_text("这个问题需要。我想想。", "zh"),
            "这个问题需要。我想想。"
        );

        // 3) Contrastive negation ("是100块，不是200块") must NEVER invert numbers!
        assert_eq!(
            polish_spoken_text("价格是100块，不是200块。", "zh"),
            "价格是 100 块，不是 200 块。"
        );
        assert_eq!(
            polish_spoken_text("原价100块，改成200块。", "zh"),
            "原价 100 块，改成 200 块。"
        );

        // 4) Ordinary ordinal nouns ("第一次/第二天/第一名/第一步") must NEVER split into numbered lists!
        assert_eq!(
            polish_spoken_text("第一次去，第二天就回来了。", "zh"),
            "第一次去，第二天就回来了。"
        );
        assert_eq!(
            polish_spoken_text("第一名是张三，第二名是李四。", "zh"),
            "第一名是张三，第二名是李四。"
        );
        assert_eq!(
            polish_spoken_text("第一步安装依赖，第二步编译代码。", "zh"),
            "第一步安装依赖，第二步编译代码。"
        );

        // 5) Pure English sentences must NOT wrongly capitalize ordinary words ("cursor", "word", "windows")
        assert_eq!(
            polish_spoken_text("Move the cursor to the word Excel.", "en"),
            "Move the cursor to the word Excel."
        );
        assert_eq!(
            polish_spoken_text("Please open the windows and react quickly.", "en"),
            "Please open the windows and react quickly."
        );
        // While Chinese+English code-switching still capitalizes dev tools properly!
        assert_eq!(
            polish_spoken_text("我在 windows 上用 cursor 写 react 和 rust。", "zh"),
            "我在 Windows 上用 Cursor 写 React 和 Rust。"
        );
    }
}
