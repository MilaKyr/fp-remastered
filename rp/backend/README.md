RP backend

# Relying party backend example

This is a simple Node.js application with the following endpoints:
* /api/data - constructs the authorisation request to the developed IdP
* /redirect - callback to redirect users to
* /api/me/:id - returns information about the user

It was built to demonstrate the Single Sign-On process. It stores users in memory but does not manage any session.
## Deployed version address: https://rp-example-backend.onrender.com
## Local version address: http://127.0.0.1:8080