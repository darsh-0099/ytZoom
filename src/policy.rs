use serde_json::{json, Value};
use url::Url;
pub const HOME: &str = "https://www.youtube.com/";
pub fn target(input: &str) -> Option<String> {
    let s = input.trim();
    if s.is_empty() {
        return None;
    }
    if s.contains("://") || (!s.contains(char::is_whitespace) && s.contains('.')) {
        let u = Url::parse(
            if s.contains("://") {
                s.to_owned()
            } else {
                format!("https://{s}")
            }
            .as_str(),
        )
        .ok()?;
        return (matches!(u.scheme(), "https" | "http") && u.has_host()).then(|| u.into());
    }
    let mut u = Url::parse("https://www.youtube.com/results").ok()?;
    u.query_pairs_mut().append_pair("search_query", s);
    Some(u.into())
}
pub fn domain(host: &str, root: &str) -> bool {
    host == root || host.strip_suffix(root).is_some_and(|s| s.ends_with('.'))
}
pub fn youtube(s: &str) -> bool {
    Url::parse(s).is_ok_and(|u| {
        u.scheme() == "https" && domain(u.host_str().unwrap_or_default(), "youtube.com")
    })
}
pub fn internal(u: &Url) -> bool {
    [
        "youtube.com",
        "youtu.be",
        "youtube-nocookie.com",
        "google.com",
        "googleusercontent.com",
    ]
    .iter()
    .any(|d| domain(u.host_str().unwrap_or_default(), d))
}
pub fn idle(hidden: bool, loading: bool, playing: bool, url: &str, v: &Value) -> bool {
    hidden
        && !loading
        && !playing
        && youtube(url)
        && v["url"] == url
        && v["playing"] == false
        && v["hasDraft"] == false
}
pub fn restore(s: &str, v: &Value) -> Option<(String, Value)> {
    let mut u = Url::parse(s).ok()?;
    let id = u.query_pairs().find(|(k, _)| k == "v")?.1.into_owned();
    let time = v["time"].as_f64()?;
    if !youtube(s)
        || u.path() != "/watch"
        || v["videoID"] != id
        || id.is_empty()
        || v["live"] != false
        || v["ad"] != false
        || time < 0.
        || !time.is_finite()
    {
        return None;
    }
    let pairs: Vec<_> = u
        .query_pairs()
        .filter(|(k, _)| !matches!(k.as_ref(), "t" | "start" | "time_continue"))
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();
    u.query_pairs_mut()
        .clear()
        .extend_pairs(pairs)
        .append_pair("t", &format!("{}s", time.min(604800.) as u64));
    Some((u.into(), json!({"videoID":id,"time":time,"paused":true})))
}
#[cfg(test)]
mod tests {
    use super::*;
    const URL: &str = "https://www.youtube.com/watch?v=a&list=b&t=1&start=3&time_continue=7";
    #[test]
    fn navigation() {
        assert_eq!(
            target(" hi & bye ").unwrap(),
            "https://www.youtube.com/results?search_query=hi+%26+bye"
        );
        assert_eq!(target("youtube.com").unwrap(), "https://youtube.com/");
        assert!(target("file:///tmp").is_none());
        assert!(target(" ").is_none());
    }
    #[test]
    fn hosts() {
        for s in [
            "http://youtube.com",
            "https://youtube.com.example.org",
            "https://notyoutube.com",
            "https://youtube.com@example.org",
        ] {
            assert!(!youtube(s))
        }
        assert!(youtube(URL));
    }
    #[test]
    fn guarded_idle() {
        let v = json!({"url":URL,"playing":false,"hasDraft":false});
        assert!(idle(true, false, false, URL, &v));
        for (h, l, p) in [
            (false, false, false),
            (true, true, false),
            (true, false, true),
        ] {
            assert!(!idle(h, l, p, URL, &v))
        }
        for k in ["playing", "hasDraft", "url"] {
            let mut bad = v.clone();
            bad[k] = json!(true);
            assert!(!idle(true, false, false, URL, &bad))
        }
        assert!(!idle(true, false, false, URL, &Value::Null));
    }
    #[test]
    fn resume() {
        let v = json!({"videoID":"a","time":42.5,"live":false,"ad":false});
        let (s, p) = restore(URL, &v).unwrap();
        assert_eq!(s, "https://www.youtube.com/watch?v=a&list=b&t=42s");
        assert_eq!(p["paused"], true);
        assert_eq!(p["time"], 42.5);
        for (k, b) in [
            ("videoID", json!("b")),
            ("time", json!(-1)),
            ("time", Value::Null),
            ("live", json!(true)),
            ("ad", json!(true)),
        ] {
            let mut bad = v.clone();
            bad[k] = b;
            assert!(restore(URL, &bad).is_none())
        }
    }
}
