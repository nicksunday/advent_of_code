from collections import Counter

def find_top_talkers(packet_logs):
    # 1. What structure do we use to store {ip: total_size}?
    usage_map = Counter({}) 

    # 2. Iterate through the logs once (O(n))
    for src_ip, dest_ip, size in packet_logs:
        # How do we update the total for this specific src_ip?
        usage_map[src_ip] += size

    # 3. How do we get the Top 3 from our results?
    # (Hint: Sorting the result keys is fine because 
    # unique IPs < total packets)
    usage_map.most_common(3)