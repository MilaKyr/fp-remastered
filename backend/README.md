
## Development
Run databases
```bash
docker run --network="host" -p "6379:6379" -d --name redis  redis --bind 0.0.0.0 
docker run --network="host" -P -p 5432:5432 -e POSTGRES_PASSWORD="password" --name postgres postgres
```