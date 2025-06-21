use std::{num::NonZeroU32, path::Path, sync::atomic::AtomicBool};

use anyhow::Context;
use gix::{
    clone::PrepareFetch,
    prepare_clone, prepare_clone_bare,
    progress::{prodash::BoxedProgress, BoxedDynNestedProgress},
    state::InProgress,
    DynNestedProgress, Url,
};

pub struct GitRepository {}

impl GitRepository {
    pub fn new() -> Self {
        Self {}
    }

    pub fn get_template(
        &self,
        url: Url,
        target_dir: impl AsRef<std::path::Path>,
    ) -> anyhow::Result<()> {
        let target_dir = target_dir.as_ref();

        let prepare_fetch = PrepareFetch::new(
            url.clone(),
            target_dir,
            gix::create::Kind::WithWorktree,
            gix::create::Options {
                destination_must_be_empty: true,
                // Will auto-probe for what the directory is capable of.
                fs_capabilities: None,
            },
            gix::open::Options::default().bail_if_untrusted(false),
        )
        .context(format!(
            "invalid options when preparing to fetch remote repository\n\turl: {}\n\ttarget_dir: {}",
            url,
            target_dir.display()
        ))?;

        let mut prepare_fetch = prepare_fetch.with_shallow(
            gix::remote::fetch::Shallow::DepthAtRemote(NonZeroU32::new(1).expect("constant")),
        );

        const MAX_RETRIES: usize = 5;
        let mut retries = 0;
        #[allow(
            unused_assignments,
            reason = "It is read in the error, the compile just can't reason through the ensure macro."
        )]
        let mut last_error = None;
        let mut repository = loop {
            match prepare_fetch.fetch_then_checkout(gix::progress::Discard, &AtomicBool::new(false))
            {
                Ok((repo, _outcome)) => break repo,
                Err(e) => last_error = Some(e),
            }

            retries += 1;
            anyhow::ensure!(
                retries < MAX_RETRIES,
                "Failed to fetch {} after {} attempts.\nError:\t{}",
                url,
                retries,
                last_error.expect("there to have been an error")
            );
        };

        retries = 0;
        #[allow(
            unused_assignments,
            reason = "It is read in the error, the compile just can't reason through the ensure macro."
        )]
        let mut last_error = None;
        let repository = loop {
            match repository.main_worktree(gix::progress::Discard, &AtomicBool::new(false)) {
                Ok((repo, _outcome)) => break repo,
                Err(e) => last_error = Some(e),
            }

            retries += 1;
            anyhow::ensure!(
                retries < MAX_RETRIES,
                "Failed to checkout HEAD for {} after {} attempts.\nError:\t{}",
                url,
                retries,
                last_error.expect("there to have been an error")
            );
        };

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_clone() {
        let repository = GitRepository::new();

        let target_dir = "/tmp/basic-clone-test";
        if std::path::Path::new(target_dir).exists() {
            std::fs::remove_dir_all(target_dir).expect("Failed to remove existing directory");
        }

        let repo = repository
            .get_template(
                Url::try_from("https://github.com/josiahbull/dotfiles").unwrap(),
                target_dir,
            )
            .unwrap();
    }
}
