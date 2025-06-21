use include_directory::{include_directory, Dir, File};

static TEMPLATE_FILES: Dir<'_> = include_directory!("$CARGO_MANIFEST_DIR/templates");

fn get_all_files(
    root: Option<&'static Dir<'static>>,
) -> Vec<&'static include_directory::File<'static>> {
    let mut files = vec![];
    let mut directories = root
        .map(|x| vec![x])
        .unwrap_or(TEMPLATE_FILES.dirs().collect::<Vec<_>>());
    loop {
        if directories.is_empty() {
            break;
        }
        let dir = directories.pop().unwrap();

        files.extend(dir.files());
        directories.extend(dir.dirs());
    }

    files
}

pub struct TemplateFiles {}

impl TemplateFiles {
    /// Returns a list of all files for the provided slugs.
    pub fn files_for_slug(slug: &str) -> Vec<&'static File<'static>> {
        let template = TEMPLATE_FILES.get_dir(slug).expect("slug to exist");
        get_all_files(Some(template))
    }

    /// Returns a list of all valid top-level template slugs.
    pub fn get_all_slugs() -> Vec<String> {
        TEMPLATE_FILES
            .dirs()
            .map(include_directory::Dir::path)
            .map(std::path::Path::file_stem)
            .map(Option::unwrap)
            .map(std::ffi::OsStr::to_str)
            .map(Option::unwrap)
            .map(|x| x.to_owned())
            .collect::<Vec<_>>()
    }
}

#[cfg(test)]
mod test {
    use super::*;

    fn get_template_files_instance() -> TemplateFiles {
        TemplateFiles {}
    }

    #[test]
    fn test_get_all_slugs() {
        let slugs = TemplateFiles::get_all_slugs();
        insta::assert_debug_snapshot!(slugs);
    }

    #[test]
    fn ensure_size_of_template_files_is_under_limit() {
        const LIMIT_BYTES: usize = 1024 * 1024 * 2; // 2mb
        let total_size: usize = get_all_files(None)
            .into_iter()
            .map(|x| x.contents().len())
            .sum();

        if total_size > LIMIT_BYTES {
            panic!("Size of {} bytes exeeds limit of {} bytes. Check the size of the templates directory!", total_size, LIMIT_BYTES);
        }
    }

    #[test]
    fn ensure_all_files_are_utf8_compliant() {
        let files = get_all_files(None);

        for file in files.into_iter() {
            file.contents_utf8().unwrap_or_else(|| {
                panic!("File at {} to be utf-8 compliant.", file.path().display())
            });
        }
    }
}
