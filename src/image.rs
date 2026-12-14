//! The image attachment: read from a path or a URL, checked for size and type, or left out.

use std::path::Path;
use std::time::Duration;

use laravel::http::client::{self, Attachment};
use laravel::stream::TryStreamExt;

use crate::pushover::IMAGE_SIZE_LIMIT;

/// The attachment for the image at `image`, a path or a URL, or `None` when it can't be read, is
/// too large or isn't an image. A relative path is read from the application's base path.
pub(crate) async fn attachment(image: &str) -> Option<Attachment> {
    let path = image.to_owned();
    let local = laravel::task::spawn_blocking(move || local_file(&path).map(|path| read_file(&path)))
        .await
        .ok()?;

    let contents = match local {
        Some(contents) => contents?,
        None => download(image).await?,
    };

    let mime = image_type(&contents)?;

    Some(Attachment::from_data(contents, basename(image)).mime(mime))
}

/// The file at `image`, if it's a file on disk.
fn local_file(image: &str) -> Option<std::path::PathBuf> {
    let path = Path::new(image);
    let path = if path.is_absolute() {
        path.to_owned()
    } else {
        laravel::config().app.base_path.join(path)
    };

    path.is_file().then_some(path)
}

/// The file's contents, reading at most one byte past the limit: a file can grow after its size is
/// checked, and files like those in `/proc` report a size of 0.
fn read_file(path: &Path) -> Option<Vec<u8>> {
    use std::io::Read;

    if std::fs::metadata(path).ok()?.len() > IMAGE_SIZE_LIMIT {
        return None;
    }

    let mut contents = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(IMAGE_SIZE_LIMIT + 1)
        .read_to_end(&mut contents)
        .ok()?;

    within_limit(contents)
}

/// How long a whole image download may take. The HTTP client's own timeout applies to each chunk
/// of a streamed body, not to the whole download.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(30);

/// The image at `url`, streamed and abandoned as soon as it passes the size limit, so a large or
/// endless body is never held in memory.
async fn download(url: &str) -> Option<Vec<u8>> {
    let response = client::get(url).stream().await.ok()?;

    if response.failed() {
        return None;
    }

    let content_length = response
        .header("content-length")
        .and_then(|length| length.trim().parse::<u64>().ok());

    if content_length.is_some_and(|length| length > IMAGE_SIZE_LIMIT) {
        return None;
    }

    let read = async move {
        let mut chunks = response.chunks();
        let mut contents = Vec::new();

        while let Some(chunk) = chunks.try_next().await.ok()? {
            contents.extend_from_slice(&chunk);

            if contents.len() as u64 > IMAGE_SIZE_LIMIT {
                return None;
            }
        }

        Some(contents)
    };

    laravel::task::timeout(DOWNLOAD_TIMEOUT, read).await.ok()?
}

fn within_limit(contents: Vec<u8>) -> Option<Vec<u8>> {
    (contents.len() as u64 <= IMAGE_SIZE_LIMIT).then_some(contents)
}

/// The file name, as PHP's `basename` gives it: after the last `/`, or also `\` on Windows.
fn basename(image: &str) -> String {
    let separators: &[char] = if cfg!(windows) { &['/', '\\'] } else { &['/'] };
    let trimmed = image.trim_end_matches(separators);

    trimmed.rsplit(separators).next().unwrap_or(trimmed).to_owned()
}

/// The content type of an image, from its first bytes, for the types PHP's `exif_imagetype`
/// recognizes by signature.
pub(crate) fn image_type(contents: &[u8]) -> Option<&'static str> {
    let starts = |signature: &[u8]| contents.starts_with(signature);

    if starts(b"GIF") {
        Some("image/gif")
    } else if starts(b"\xff\xd8\xff") {
        Some("image/jpeg")
    } else if starts(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if starts(b"FWS") || starts(b"CWS") {
        Some("application/x-shockwave-flash")
    } else if starts(b"8BPS") {
        Some("image/psd")
    } else if starts(b"BM") {
        Some("image/bmp")
    } else if starts(b"\xff\x4f\xff") {
        Some("application/octet-stream")
    } else if starts(b"II\x2a\x00") || starts(b"MM\x00\x2a") {
        Some("image/tiff")
    } else if starts(b"\x00\x00\x00\x0cjP  \x0d\x0a\x87\x0a") {
        Some("image/jp2")
    } else if starts(b"FORM") {
        Some("image/iff")
    } else if starts(b"\x00\x00\x01\x00") {
        Some("image/vnd.microsoft.icon")
    } else if starts(b"RIFF") && contents.get(8..12) == Some(b"WEBP") {
        Some("image/webp")
    } else if is_avif(contents) {
        Some("image/avif")
    } else {
        None
    }
}

/// Whether the bytes start with an ISO BMFF `ftyp` box whose brands include AVIF.
fn is_avif(contents: &[u8]) -> bool {
    if contents.get(4..8) != Some(b"ftyp") {
        return false;
    }

    let Some(size) = contents
        .get(0..4)
        .map(|size| u32::from_be_bytes([size[0], size[1], size[2], size[3]]) as usize)
    else {
        return false;
    };

    let end = size.min(contents.len());

    if end < 16 {
        return false;
    }

    let (major, _) = contents[8..12].as_chunks::<4>();
    let (compatible, _) = contents[16..end].as_chunks::<4>();

    major
        .iter()
        .chain(compatible)
        .any(|brand| brand == b"avif" || brand == b"avis")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_image_signatures() {
        assert_eq!(image_type(b"GIF89a..."), Some("image/gif"));
        assert_eq!(image_type(b"\xff\xd8\xff\xe0..."), Some("image/jpeg"));
        assert_eq!(image_type(b"\x89PNG\r\n\x1a\n...."), Some("image/png"));
        assert_eq!(image_type(b"BM...."), Some("image/bmp"));
        assert_eq!(image_type(b"RIFF\x00\x00\x00\x00WEBPVP8 "), Some("image/webp"));
        assert_eq!(image_type(b"II\x2a\x00...."), Some("image/tiff"));
        assert_eq!(image_type(b"\x00\x00\x01\x00...."), Some("image/vnd.microsoft.icon"));
        assert_eq!(
            image_type(b"\x00\x00\x00\x1cftypavif\x00\x00\x00\x00avifmif1miaf"),
            Some("image/avif")
        );
        assert_eq!(
            image_type(b"\x00\x00\x00\x18ftypmif1\x00\x00\x00\x00avifmiaf"),
            Some("image/avif")
        );
    }

    #[test]
    fn rejects_other_files() {
        assert_eq!(image_type(b"%PDF-1.7"), None);
        assert_eq!(image_type(b"hello"), None);
        assert_eq!(image_type(b""), None);
        assert_eq!(image_type(b"RIFF\x00\x00\x00\x00WAVEfmt "), None);
        assert_eq!(image_type(b"\x00\x00\x00\x18ftypisom\x00\x00\x00\x00isommp41"), None);
    }

    #[test]
    fn takes_the_base_name_like_php() {
        assert_eq!(basename("/var/images/photo.png"), "photo.png");
        assert_eq!(basename("https://example.com/a/b.jpg?size=2"), "b.jpg?size=2");
        assert_eq!(basename("photo.png"), "photo.png");
        assert_eq!(basename("images/"), "images");
        let expected = if cfg!(windows) {
            "photo.png"
        } else {
            r"C:\images\photo.png"
        };
        assert_eq!(basename(r"C:\images\photo.png"), expected);
    }
}
