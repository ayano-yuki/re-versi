"""Measure cold computation separately from cached HTTP responses on a running API."""
import argparse
import json
import statistics
import time
from pathlib import Path
from urllib.request import Request, urlopen


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--url', default='http://127.0.0.1:8080/api')
    parser.add_argument('--target', type=Path, required=True)
    parser.add_argument('--repeat', type=int, default=5)
    parser.add_argument('--timeout', type=float, default=180)
    args = parser.parse_args()
    if args.repeat < 1:
        parser.error('--repeat must be positive')
    value = json.loads(args.target.read_text(encoding='utf-8'))
    payload = json.dumps({'N': value['N'], 'board': value['board']}).encode()
    results = []
    for _ in range(args.repeat):
        start = time.perf_counter()
        request = Request(args.url.rstrip('/') + '/v1/solve', payload,
                          {'Content-Type': 'application/json'}, method='POST')
        with urlopen(request, timeout=args.timeout) as response:
            body = json.load(response)
        elapsed = (time.perf_counter() - start) * 1000
        if body['status'] not in ('found', 'unreachable'):
            raise RuntimeError(f'Incomplete result: {body["status"]}')
        results.append({'http_ms': round(elapsed, 3), 'cache_hit': body['stats']['cache_hit']})
    cold = [r['http_ms'] for r in results if not r['cache_hit']]
    warm = [r['http_ms'] for r in results if r['cache_hit']]
    print(json.dumps({'target': args.target.stem, 'status': body['status'],
                     'counts': body['counts'], 'work_units': body['stats']['work_units'],
                     'cold_ms': cold, 'cached_median_ms': statistics.median(warm) if warm else None,
                     'requests': results}, indent=2))


if __name__ == '__main__':
    main()
