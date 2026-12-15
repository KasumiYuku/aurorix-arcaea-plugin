#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use aurorix_arcaea_plugin::backend::{ArcBackendNext, BackendConfig};
use aurorix_arcaea_plugin::index::{ArcaIndex, SyncOutcome};
use aurorix_arcaea_plugin::model::Region;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const SNAPSHOT: &str = r#"{
  "etag": "v2",
  "songs": [
    {
      "song_id": "newcomer",
      "title": "Newcomer",
      "artist": "Feryquitous",
      "set": "newpack",
      "pack_name": "New Pack",
      "pack_name_zh": "新曲包",
      "aliases": ["新曲"],
      "charts": [
        {
          "rating_class": 2,
          "difficulty": "FTR",
          "rating": 10,
          "constant": 10.1,
          "chart_designer": "TaroNuke"
        }
      ]
    }
  ],
  "packs": [
    {
      "id": "newpack",
      "name": "New Pack",
      "name_zh": "新曲包",
      "section": "main",
      "sort": 1,
      "aliases": ["新包"]
    }
  ]
}"#;

async fn serve() -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind(("127.0.0.1", 0))
        .await
        .expect("假后端要能监听本地端口");
    let address = listener.local_addr().expect("假后端要能拿到监听地址");
    let hits = Arc::new(AtomicUsize::new(0));
    let counter = Arc::clone(&hits);
    tokio::spawn(async move {
        loop {
            let Ok((mut socket, _)) = listener.accept().await else {
                break;
            };
            counter.fetch_add(1, Ordering::Relaxed);
            let mut buffer = [0u8; 8192];
            let _ = socket.read(&mut buffer).await;
            let head = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nETag: \"v2\"\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                SNAPSHOT.len()
            );
            let _ = socket.write_all(head.as_bytes()).await;
            let _ = socket.write_all(SNAPSHOT.as_bytes()).await;
            let _ = socket.flush().await;
            let _ = socket.shutdown().await;
        }
    });
    (format!("http://{address}/"), hits)
}

fn backend(base: &str) -> ArcBackendNext {
    let config = BackendConfig::new(base)
        .token("dev-token")
        .timeout(Duration::from_secs(2))
        .retries(0, Duration::from_millis(10));
    ArcBackendNext::new(config).expect("客户端要能构建")
}

#[tokio::test]
async fn a_backend_update_reaches_both_regions_and_every_entity_index() {
    let (base, hits) = serve().await;
    let backend = backend(base.as_str());
    let index = ArcaIndex::with_cache(None);
    assert!(!index.ready(Region::Intl), "同步前不该有快照");
    assert!(!index.ready(Region::Cn), "同步前不该有快照");

    let results = index.sync_regions(&backend).await;
    assert_eq!(results.len(), 2, "国际服与国服都必须刷到");
    for item in &results {
        assert_eq!(
            item.outcome.as_ref().ok(),
            Some(&SyncOutcome::Updated { total: 1 }),
            "{} 没跟上新曲库",
            item.region.as_str()
        );
    }
    assert_eq!(
        hits.load(Ordering::Relaxed),
        2,
        "两个区各拉一次快照，不多不少"
    );

    for region in [Region::Intl, Region::Cn] {
        let snapshot = index.snapshot(region).expect("快照要装好");
        assert_eq!(snapshot.etag(), "v2", "换入的必须是新 ETag");
        assert!(
            snapshot.song("newcomer").is_some(),
            "{} 的曲目索引没跟上",
            region.as_str()
        );
        assert_eq!(snapshot.packs().exact("new pack"), Some("New Pack"));
        assert_eq!(snapshot.packs().alias_exact("新包"), Some("New Pack"));
        assert_eq!(snapshot.artists().exact("feryquitous"), Some("Feryquitous"));
        assert_eq!(snapshot.designers().exact("taronuke"), Some("TaroNuke"));
        assert_eq!(
            index
                .resolve(region, "新曲")
                .map(|found| found.matched.best.song.id),
            Some(String::from("newcomer")),
            "{} 的别名检索没跟上",
            region.as_str()
        );
    }
}
