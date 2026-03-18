# Backend for the Identity and profile management app (Noone.click)


## Deployed version:
Visit: https://backend.noone.click

#### To check if it's running
```bash
curl -X GET https://backend.noone.click/health
```

## Local in docker:
Visit: http://127.0.0.1:8000

#### To check if it's running
```bash
curl -X GET http://127.0.0.1:8000/health
```

docker run --network="host" -p "6379:6379" -d --name redis  redis --bind 0.0.0.0
docker run --network="host" -P -p 5432:5432 -e POSTGRES_PASSWORD="password" --name postgres postgres