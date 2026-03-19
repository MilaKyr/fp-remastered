# Identity and Profile Management App for privacy-oriented users

## Main features:
* User data is encrypted in the browser
* Single Sign-On using the OpenID Connect protocol + custom modifications
* Dashboards for users and relying parties

![alt text](./readme_imgs/rating-oauch.png "General")

## Deployed version address: https://noone.click
### Check SSO by authenticating on https://rp-example.onrender.com/


## Local version address:

Please, get the **.env** file with the PRIVATE KEY from the link added to the report, and then:

```bash
sudo docker compose build
sudo docker compose --env-file .env up
```
