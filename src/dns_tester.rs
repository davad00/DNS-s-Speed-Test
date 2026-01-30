use std::net::IpAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use trust_dns_resolver::config::{NameServerConfig, Protocol, ResolverConfig, ResolverOpts};
use trust_dns_resolver::TokioAsyncResolver;

#[derive(Debug, Clone)]
pub struct DnsProvider {
    pub name: String,
    pub primary_ip: String,
    pub secondary_ip: String,
}

#[derive(Debug, Clone)]
pub struct TestResult {
    pub provider: String,
    pub primary_ip: String,
    pub secondary_ip: String,
    pub avg_time: Option<f64>,
    pub min_time: Option<f64>,
    pub max_time: Option<f64>,
    pub success_rate: f64,
}

pub fn get_dns_providers() -> Vec<DnsProvider> {
    vec![
        DnsProvider { 
            name: "Cloudflare".to_string(), 
            primary_ip: "1.1.1.1".to_string(),
            secondary_ip: "1.0.0.1".to_string(),
        },
        DnsProvider { 
            name: "Google".to_string(), 
            primary_ip: "8.8.8.8".to_string(),
            secondary_ip: "8.8.4.4".to_string(),
        },
        DnsProvider { 
            name: "Quad9".to_string(), 
            primary_ip: "9.9.9.9".to_string(),
            secondary_ip: "149.112.112.112".to_string(),
        },
        DnsProvider { 
            name: "OpenDNS".to_string(), 
            primary_ip: "208.67.222.222".to_string(),
            secondary_ip: "208.67.220.220".to_string(),
        },
        DnsProvider { 
            name: "Comodo".to_string(), 
            primary_ip: "8.26.56.26".to_string(),
            secondary_ip: "8.20.247.20".to_string(),
        },
        DnsProvider { 
            name: "AdGuard".to_string(), 
            primary_ip: "94.140.14.14".to_string(),
            secondary_ip: "94.140.15.15".to_string(),
        },
        DnsProvider { 
            name: "CleanBrowsing".to_string(), 
            primary_ip: "185.228.168.9".to_string(),
            secondary_ip: "185.228.169.9".to_string(),
        },
        DnsProvider { 
            name: "Alternate DNS".to_string(), 
            primary_ip: "76.76.19.19".to_string(),
            secondary_ip: "76.223.122.150".to_string(),
        },
        DnsProvider { 
            name: "DNS.WATCH".to_string(), 
            primary_ip: "84.200.69.80".to_string(),
            secondary_ip: "84.200.70.40".to_string(),
        },
        DnsProvider { 
            name: "Yandex DNS".to_string(), 
            primary_ip: "77.88.8.8".to_string(),
            secondary_ip: "77.88.8.1".to_string(),
        },
    ]
}

pub fn get_test_domains() -> Vec<String> {
    vec![
        "google.com".to_string(),
        "facebook.com".to_string(),
        "youtube.com".to_string(),
        "amazon.com".to_string(),
        "wikipedia.org".to_string(),
    ]
}

async fn test_dns_query(resolver: &TokioAsyncResolver, domain: &str) -> Option<Duration> {
    let start = Instant::now();
    match tokio::time::timeout(Duration::from_secs(5), resolver.lookup_ip(domain)).await {
        Ok(Ok(_)) => Some(start.elapsed()),
        _ => None,
    }
}

pub async fn test_provider(provider: &DnsProvider, domains: &[String]) -> TestResult {
    // Parse both IPs
    let primary_ip: IpAddr = match provider.primary_ip.parse() {
        Ok(ip) => ip,
        Err(_) => {
            return TestResult {
                provider: provider.name.clone(),
                primary_ip: provider.primary_ip.clone(),
                secondary_ip: provider.secondary_ip.clone(),
                avg_time: None,
                min_time: None,
                max_time: None,
                success_rate: 0.0,
            };
        }
    };

    let secondary_ip: IpAddr = match provider.secondary_ip.parse() {
        Ok(ip) => ip,
        Err(_) => {
            return TestResult {
                provider: provider.name.clone(),
                primary_ip: provider.primary_ip.clone(),
                secondary_ip: provider.secondary_ip.clone(),
                avg_time: None,
                min_time: None,
                max_time: None,
                success_rate: 0.0,
            };
        }
    };

    // Configure resolver with both primary and secondary DNS
    let mut config = ResolverConfig::new();
    config.add_name_server(NameServerConfig {
        socket_addr: (primary_ip, 53).into(),
        protocol: Protocol::Udp,
        tls_dns_name: None,
        trust_negative_responses: true,
        bind_addr: None,
    });
    config.add_name_server(NameServerConfig {
        socket_addr: (secondary_ip, 53).into(),
        protocol: Protocol::Udp,
        tls_dns_name: None,
        trust_negative_responses: true,
        bind_addr: None,
    });

    let resolver = TokioAsyncResolver::tokio(config, ResolverOpts::default());

    let mut times = Vec::new();
    let mut successful = 0;

    // Test each domain multiple times for better accuracy
    for domain in domains {
        if let Some(duration) = test_dns_query(&resolver, domain).await {
            times.push(duration.as_secs_f64() * 1000.0); // Convert to milliseconds
            successful += 1;
        }
    }

    let success_rate = (successful as f64 / domains.len() as f64) * 100.0;

    if times.is_empty() {
        TestResult {
            provider: provider.name.clone(),
            primary_ip: provider.primary_ip.clone(),
            secondary_ip: provider.secondary_ip.clone(),
            avg_time: None,
            min_time: None,
            max_time: None,
            success_rate,
        }
    } else {
        let avg = times.iter().sum::<f64>() / times.len() as f64;
        let min = times.iter().cloned().fold(f64::INFINITY, f64::min);
        let max = times.iter().cloned().fold(f64::NEG_INFINITY, f64::max);

        TestResult {
            provider: provider.name.clone(),
            primary_ip: provider.primary_ip.clone(),
            secondary_ip: provider.secondary_ip.clone(),
            avg_time: Some(avg),
            min_time: Some(min),
            max_time: Some(max),
            success_rate,
        }
    }
}

pub async fn run_all_tests(
    providers: Vec<DnsProvider>,
    domains: Vec<String>,
    progress_callback: Arc<tokio::sync::Mutex<Box<dyn FnMut(usize, usize) + Send>>>,
) -> Vec<TestResult> {
    let total = providers.len();
    let mut results = Vec::new();

    // Test providers sequentially to show proper progress
    for (idx, provider) in providers.into_iter().enumerate() {
        let result = test_provider(&provider, &domains).await;
        results.push(result);
        
        // Update progress after each provider
        progress_callback.lock().await(idx + 1, total);
    }

    // Sort results by speed
    results.sort_by(|a, b| {
        match (a.avg_time, b.avg_time) {
            (Some(a_time), Some(b_time)) => a_time.partial_cmp(&b_time).unwrap(),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
    });

    results
}
