use bevy_asset::io::{Reader, SliceReader, VecReader};
use futures_lite::{
    future::block_on,
    io::{AsyncReadExt, AsyncSeekExt},
};
use std::io::{self, SeekFrom, Write};

async fn record(mut reader: impl Reader, out: &mut impl Write) -> io::Result<()> {
    for i in 0..2048u64 {
        let delta = ((13 * i) % 73) as i64 - 40;
        let seek = match i % 8 {
            0 => SeekFrom::Start((i * 19) % 100),
            1 | 5 => SeekFrom::Current(delta),
            2 | 6 => SeekFrom::End(delta),
            3 => SeekFrom::Start(u64::MAX),
            4 => SeekFrom::Start(i % 17),
            _ => SeekFrom::Current(i64::MIN),
        };
        let result = reader.seekable().unwrap().seek(seek).await;
        if let Err(e) = &result {
            assert_eq!(e.kind(), io::ErrorKind::InvalidInput);
        }
        out.write_all(&[result.is_ok() as u8])?;
        let len = (i * 7 % 18) as usize;
        let mut dest = vec![0x55];
        let count = if i % 5 == 0 {
            Reader::read_to_end(&mut reader, &mut dest).await?
        } else {
            let mut buf = [0; 18];
            let n = reader.read(&mut buf[..len]).await?;
            dest.extend_from_slice(&buf[..n]);
            n
        };
        out.write_all(
            &reader
                .seekable()
                .unwrap()
                .seek(SeekFrom::Current(0))
                .await?
                .to_le_bytes(),
        )?;
        out.write_all(&[count as u8])?;
        out.write_all(&dest)?;
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let data: Vec<u8> = (0..67).map(|i| (i * 37) as u8).collect();
    let mut out = io::BufWriter::new(io::stdout().lock());
    block_on(record(SliceReader::new(&data), &mut out))?;
    block_on(record(VecReader::new(data), &mut out))?;
    out.flush()
}
