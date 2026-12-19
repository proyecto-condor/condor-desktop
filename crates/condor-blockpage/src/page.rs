use condor_engine::{Domain, defang};

use crate::strings::{LINE, TITLE};

const PAGE: &str = include_str!("page.html");
const LOGO: &str = include_str!("wordmark.svg");

/// The page for `host`, as the browser named it. What is not a domain is left out, so nothing
/// else a request carries reaches the page.
pub(crate) fn render(host: &str) -> String {
    let name = host.split_once(':').map_or(host, |(name, _port)| name);
    let site = Domain::parse(name).map_or_else(
        |_| String::new(),
        |domain| format!(r#"<div class="site">{}</div>"#, defang(&domain)),
    );
    PAGE.replace("{title}", TITLE)
        .replace("{line}", LINE)
        .replace("{logo}", LOGO)
        .replace("{site}", &site)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_the_site_so_it_cannot_be_clicked() {
        let page = render("pagos-banco.test:80");
        assert!(page.contains("pagos-banco[.]test"));
        assert!(!page.contains("pagos-banco.test"));
    }

    #[test]
    fn leaves_out_what_is_not_a_domain() {
        let page = render("<script>alert(1)</script>");
        assert!(!page.contains("<script"));
        assert!(page.contains(TITLE));
    }
}
