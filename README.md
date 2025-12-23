
## Development
Run databases
```bash
docker run -p "6379:6379" -d --name redis  redis --bind 0.0.0.0
docker run --rm -it --name postgres-client --network="host" postgres
```