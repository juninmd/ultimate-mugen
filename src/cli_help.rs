pub const USAGE: &str = "\
Ultimate MUGEN: fighting engine compatible with M.U.G.E.N

Usage: ultimate-mugen [options]

Window and input
  --res WxH                 Start window size, e.g. --res 1920x1080
  --4k                      3840x2160 window
  --fullscreen              Start in fullscreen
  --touch                   Force the touch controls
  --mute                    No audio

Online (rollback netplay over UDP)
  --netplay 1|2             Your side
  --peer HOST:PORT          The other player
  --port PORT               Local UDP port
  --delay FRAMES            Input delay
  --chars A,B               Fighters for both sides
  --stage ID                Stage
  --spectate                Watch a match (needs --peer)

Updates
  --version                 Print the version and exit
  --check-update            Print whether a newer release exists and exit
  --update                  Install the newest release and exit
  --no-auto-update          Keep the notice, hide the update prompt
  --no-update-check         Skip the update check

Testing
  --smoke DIR               In-engine smoke test, report in DIR
  --shots DIR               Screenshot tour saved in DIR
  --shots-audio             Keep sound during the screenshot tour
  --scan-report             Print roster size, load time and memory, then exit

  -h, --help                Show this help and exit
";

pub fn requested(args: &[String]) -> bool {
    args.iter().skip(1).any(|a| a == "--help" || a == "-h")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn help_flags_are_recognized_only_as_arguments() {
        assert!(requested(&args(&["ultimate-mugen", "--help"])));
        assert!(requested(&args(&[
            "ultimate-mugen",
            "--res",
            "1280x720",
            "-h"
        ])));
        assert!(!requested(&args(&["--help"])));
        assert!(!requested(&args(&["ultimate-mugen", "--res", "1280x720"])));
    }

    #[test]
    fn usage_lists_every_documented_flag() {
        for flag in [
            "--res",
            "--4k",
            "--fullscreen",
            "--touch",
            "--mute",
            "--netplay",
            "--peer",
            "--spectate",
            "--version",
            "--check-update",
            "--update",
            "--no-auto-update",
            "--no-update-check",
            "--smoke",
            "--shots",
            "--shots-audio",
            "--scan-report",
        ] {
            assert!(USAGE.contains(flag), "{flag} missing from --help");
        }
    }
}
