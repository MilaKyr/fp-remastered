# Relying party backend example

This is a simple Node.js application that have the following endpoints:

* /api/data - constructs the authorisation request to the developed IdP
* /redirect - callback to redirect users to
* /api/me/:id - returns information about the user

It was built to demostrate the Single-Sign On process, it stores users in memory and does not manage any session.


## Deployed version:
Visit: https://rp-example-backend.onrender.com



## Local in docker:
Visit: http://127.0.0.1:8080