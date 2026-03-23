# Identity and Profile Management App for privacy-oriented users

## Main features:
* User data is encrypted in the browser
* Single Sign-On using the OpenID Connect protocol + custom modifications
* Dashboards for users and relying parties

![alt text](./readme_imgs/rating-oauch.png "General")


## Deployed version address: https://noone.click
### Check SSO by authenticating on https://rp-example.onrender.com/

Please, take credentials to deployed and local versions from **Appendix F.** in the report!

## Local version address:

Please, get the **.env** file with the PRIVATE KEY from the link added to the report, and then:

```bash
sudo docker compose build
sudo docker compose --env-file .env up
```

#### Backend tests
To run tests :
```bash
sudo docker exec -it uol_fp-backend-1 cargo test --all
```

To run coverage:
```bash
sudo docker exec -it uol_fp-backend-1 cargo tarpaulin --engine Llvm --out Html --out Stdout
```

#### Frontend tests

To run tests :
```bash
sudo docker exec -it uol_fp-www-frontend-1 npm run test
```
