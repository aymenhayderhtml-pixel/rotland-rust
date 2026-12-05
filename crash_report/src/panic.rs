use std::any::Any;

/// Turns a panic payload into text. Covers `&str`, `String`, and anything else.
pub fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "(non-text panic payload)".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crash_panic_message_reads_str_string_and_other() {
        let text: Box<dyn Any + Send> = Box::new("plain");
        assert_eq!(panic_message(&*text), "plain");
        let owned: Box<dyn Any + Send> = Box::new("owned".to_string());
        assert_eq!(panic_message(&*owned), "owned");
        let other: Box<dyn Any + Send> = Box::new(42_u32);
        assert_eq!(panic_message(&*other), "(non-text panic payload)");
    }
}
