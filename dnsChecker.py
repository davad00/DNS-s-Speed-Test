import dns.resolver
import time
import statistics
from concurrent.futures import ThreadPoolExecutor, as_completed

# List of DNS providers to test
dns_providers = {
    "Cloudflare": "1.1.1.1",
    "Google": "8.8.8.8",
    "Quad9": "9.9.9.9",
    "OpenDNS": "208.67.222.222",
    "Comodo": "8.26.56.26",
    "AdGuard": "94.140.14.14",
    "CleanBrowsing": "185.228.168.9",
    "Alternate DNS": "76.76.19.19",
    "DNS.WATCH": "84.200.69.80",
    "Yandex DNS": "77.88.8.8"
}

# List of domains to test
test_domains = [
    "google.com",
    "facebook.com",
    "youtube.com",
    "amazon.com",
    "wikipedia.org"
]

def test_dns_speed(provider, ip, domain):
    resolver = dns.resolver.Resolver()
    resolver.nameservers = [ip]
    
    start_time = time.time()
    try:
        resolver.resolve(domain)
        end_time = time.time()
        return end_time - start_time
    except:
        return None

def run_tests():
    results = {}
    
    for provider, ip in dns_providers.items():
        print(f"Testing {provider}...")
        provider_times = []
        
        with ThreadPoolExecutor(max_workers=5) as executor:
            future_to_domain = {executor.submit(test_dns_speed, provider, ip, domain): domain for domain in test_domains}
            for future in as_completed(future_to_domain):
                domain = future_to_domain[future]
                try:
                    time = future.result()
                    if time is not None:
                        provider_times.append(time)
                except Exception as exc:
                    print(f"{provider} generated an exception for {domain}: {exc}")
        
        if provider_times:
            avg_time = statistics.mean(provider_times)
            results[provider] = avg_time
        else:
            results[provider] = float('inf')
    
    return results

def main():
    results = run_tests()
    sorted_results = sorted(results.items(), key=lambda x: x[1])
    
    print("\nResults (sorted by speed):")
    print("---------------------------")
    for provider, avg_time in sorted_results:
        if avg_time != float('inf'):
            print(f"{provider}: {avg_time:.4f} seconds")
        else:
            print(f"{provider}: Failed to resolve")

if __name__ == "__main__":
    main()
