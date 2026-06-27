use dialoguer::theme::Theme;

pub struct CustomTheme;

impl Theme for CustomTheme
{
    fn format_select_prompt_item(
        &self,
        f: &mut dyn std::fmt::Write,
        text: &str,
        active: bool,
    ) -> std::fmt::Result
    {
        if active
        {
            write!(f, " [{}]", text)
        }
        else
        {
            write!(f, "  {}", text)
        }
    }

    fn format_select_prompt(&self, f: &mut dyn std::fmt::Write, prompt: &str) -> std::fmt::Result 
    {
        write!(f, "{} (Navigate with arrow keys).", prompt)
    }
}
