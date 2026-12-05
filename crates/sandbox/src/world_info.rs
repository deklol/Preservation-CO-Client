//! Original English world status line; all online values come from the session.
use sandbox_net::telemetry::Calendar;
pub fn line(
    server: &str,
    cell: Option<[u16; 2]>,
    ping: Option<u32>,
    fps: Option<u32>,
    date: Option<Calendar>,
) -> String {
    let cell = cell.map_or_else(|| "---,---".to_owned(), |[x, y]| format!("{x:03},{y:03}"));
    let ping = ping.map_or_else(|| "----".to_owned(), |p| format!("{p:04}"));
    let fps = fps.map_or_else(|| "--".to_owned(), |f| format!("{f:02}"));
    let date = date.map_or_else(|| "--/--/---- --- --:--".to_owned(), Calendar::label);
    format!("[{server}] ({cell}) Ping: {ping}; Fps: {fps}; {date}")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_english_fields_use_session_values_and_minimum_widths() {
        let date = Calendar {
            year: 1969,
            month: 12,
            day: 31,
            hour: 16,
            minute: 42,
            second: 0,
            weekday: 3,
        };
        assert_eq!(
            line("Lab5065", Some([422, 370]), Some(47), Some(20), Some(date)),
            "[Lab5065] (422,370) Ping: 0047; Fps: 20; 12/31/1969 Wednesday 16:42"
        );
        assert!(
            line("Other", Some([4, 9]), Some(12345), Some(144), None)
                .starts_with("[Other] (004,009) Ping: 12345; Fps: 144;")
        );
        assert_eq!(
            line("Offline", None, None, None, None),
            "[Offline] (---,---) Ping: ----; Fps: --; --/--/---- --- --:--"
        );
    }
}
