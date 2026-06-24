use dialoguer::theme::Theme;

pub struct CustomTheme;

impl Theme for CustomTheme
{
    fn format_multi_select_prompt_item(
        &self,
        f: &mut dyn std::fmt::Write,
        text: &str,
        _checked: bool,
        active: bool,
    ) -> std::fmt::Result
    {
        if active
        {
            write!(f, "[{}]", text)
        }
        else
        {
            write!(f, " {}", text)
        }
    }
}
