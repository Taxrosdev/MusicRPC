use crate::player::Metadata;

pub fn format_str(mut template: String, metadata: &Metadata) -> String {
    if let Some(title) = &metadata.title {
        template = template.replace("%T", title);
    };
    if let Some(album) = &metadata.album {
        template = template.replace("%a", album);
    };
    if let Some(artists) = &metadata.artist {
        template = template.replace("%A", &artists.join(", "));
    };

    template
}
