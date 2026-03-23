// Code snippets for Javascript
export function jsCode(endpoint: string, authMethod: string): string {
    const start = `
const response = await fetch("https://backend.noone.click/oauth${endpoint}", {
    method: "POST",`;
    const end = `
const data = await response.json();
console.log(data);`;
    return authMethod === "Secret Basic" ? `
const auth = base64.encode("<CLIENT_ID>:<CLIENT_SECRET>");
const body = new URLSearchParams();
body.set("token", "<TOKEN>");
body.set("token_type", "<TOKEN_TYPE>");
${start}
    body: body
});
${end};
` : authMethod === "Secret POST" ? `
const body = new URLSearchParams();
body.set("token", "<TOKEN>");
body.set("token_type", "<TOKEN_TYPE>");
body.set("client_id", ""<CLIENT_ID>");
body.set("client_secret", "<CLIENT_SECRET>");
${start}
    body: body
});
${end};
` : authMethod === "Secret JWT" ? `
var jwt = require('jsonwebtoken');

const JTI = "<UNIQUE_JWT_TOKEN_ID>"

var jwt_token = jwt.sign({jti: JTI}, "<CLIENT_SECRET>", {
    expiresIn: '1h',
    audience: "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    issuer: "<CLIENT_ID>",
    subject: "<CLIENT_ID>"
});
const body = new URLSearchParams();
body.set("token", "<TOKEN>");
body.set("token_type", "<TOKEN_TYPE>");
body.set("client_id", ""<CLIENT_ID>");
body.set("client_assertion", jwt_token);
body.set("client_assertion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer");
${start}
    body: body
});
${end};
` : `
var jwt = require('jsonwebtoken');

const JTI = "<UNIQUE_JWT_TOKEN_ID>"

var privateKey = fs.readFileSync('private.key');
var jwt_token = jwt.sign({jti: JTI}, privateKey, {
    algorithm: 'RS256',
    expiresIn: '1h',
    audience: "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    issuer: "<CLIENT_ID>",
    subject: "<CLIENT_ID>"
});
const body = new URLSearchParams();
body.set("token", "<TOKEN>");
body.set("token_type", "<TOKEN_TYPE>");
body.set("client_id", ""<CLIENT_ID>");
body.set("client_assertion", jwt_token);
body.set("client_assertion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer");
const response = await fetch("https://backend.noone.click/oauth${endpoint}", {
    method: "POST",
    body: body
});
${end};
`;
}

// Code snippets to refresh the tokens for Javascript
export function refreshJs(authMethod: string): string {
    const start = `
const response = await fetch("https://backend.noone.click/oauth/token", {
    method: "POST"`;
    const end = `
const data = await response.json();
console.log(data);`;
    return authMethod === "Secret Basic" ? `
const auth = base64.encode("<CLIENT_ID>:<CLIENT_SECRET>");
const body = new URLSearchParams();
body.set("refresh_token", "<TOKEN>");
body.set("grant_type", "refresh_token");
${start}
    headers: {
        "Authorization": "Basic \${auth}",
    },
    body: body
});
${end};
` : authMethod === "Secret POST" ? `
const body = new URLSearchParams();
body.set("refresh_token", "<TOKEN>");
body.set("grant_type", "refresh_token");
body.set("client_id", "<CLIENT_ID>");
body.set("client_secret","<CLIENT_SECRET>");
${start},
    body: body,
});
${end};
` : authMethod === "Secret JWT" ? `
var jwt = require('jsonwebtoken');

const JTI = "<UNIQUE_JWT_TOKEN_ID>"

var jwt_token = jwt.sign({jti: JTI}, "<CLIENT_SECRET>", {
    expiresIn: '1h',
    audience: "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    issuer: "<CLIENT_ID>",
    subject: "<CLIENT_ID>"
});

const body = new URLSearchParams();
body.set("refresh_token", "<TOKEN>");
body.set("grant_type", "refresh_token");
body.set("client_id", "<CLIENT_ID>");
body.set("client_assertion", jwt_token);
body.set("client_assertion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer");
${start},
    body: body
});
${end};
` : `
var jwt = require('jsonwebtoken');

const JTI = "<UNIQUE_JWT_TOKEN_ID>"

var privateKey = fs.readFileSync('private.key');
var jwt_token = jwt.sign({jti: JTI}, privateKey, {
    algorithm: 'RS256',
    expiresIn: '1h',
    audience: "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    issuer: "<CLIENT_ID>",
    subject: "<CLIENT_ID>"
});
const body = new URLSearchParams();
body.set("refresh_token", "<TOKEN>");
body.set("grant_type", "refresh_token");
body.set("client_id", "<CLIENT_ID>");
body.set("client_assertion", jwt_token);
body.set("client_assertion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer");
const response = await fetch("https://backend.noone.click/oauth/token", {
    method: "POST",
    body:body
});
${end};
`;
}


// Code snippets for Curl
export function curlCode(endpoint: string, authMethod: string): string {
    return authMethod === "Secret Basic" ? `
curl --request POST
'https://backend.noone.click/oauth${endpoint}'
--header 'Authorization: Basic <CLIENT_ID:CLIENT_SECRET>'
--header 'Content-Type: application/x-www-form-urlencoded'
--data 'token_type=<TOKEN_TYPE>&token=<TOKEN>'
` : authMethod === "Secret POST" ? `
curl --request POST
'https://backend.noone.click/oauth${endpoint}'
--header 'Content-Type: application/x-www-form-urlencoded'
--data 'token_type=<TOKEN_TYPE>&token=<TOKEN>&client_id=<CLEINT_ID>&client_secret=<CLIENT_SECRET>'
` : `
curl --request POST
'https://backend.noone.click/oauth${endpoint}'
--header 'Content-Type: application/x-www-form-urlencoded'
--data 'token_type=<TOKEN_TYPE>&^
            token=<TOKEN>&^
            client_id=<CLEINT_ID>&^
            client_secret=<CLIENT_SECRET>&^
            client_assertion=<JWT>&^ 
            client_assetion_type=urn:ietf:params:oauth:client-assertion-type:jwt-bearer'
`;
}

// Code snippets to refresh tokens for Curl
export function refreshCurl(authMethod: string): string {
    return authMethod === "Secret Basic" ? `
curl --request POST
'https://backend.noone.click/oauth/token'
--header 'Authorization: Basic <CLIENT_ID:CLIENT_SECRET>'
--header 'Content-Type: application/x-www-form-urlencoded'
--data 'grant_type=refresh_token&token=<token>'
` : authMethod === "Secret POST" ? `
curl --request POST
'https://backend.noone.click/oauth/token'
--header 'Content-Type: application/x-www-form-urlencoded'
--data 'grant_type=refresh_token&token=<TOKEN>&client_id=<CLEINT_ID>&client_secret=<CLIENT_SECRET>'
` : `
curl --request POST
'https://backend.noone.click/oauth/token'
--header 'Content-Type: application/x-www-form-urlencoded'
--data 'grant_type=refresh_token&^
        token=<TOKEN>&^
        client_id=<CLEINT_ID>&^
        client_assertion=<JWT>&^
        client_assetion_type=urn:ietf:params:oauth:client-assertion-type:jwt-bearer'
`;
}

// Code snippets for Python
export function pythonCode(endpoint: string, authMethod: string): string {
    return authMethod === "Secret Basic" ? `
import requests
import urllib.parse
from requests.auth import HTTPBasicAuth

payload = {"token": "<TOKEN>", "token_type": "<TOKEN_TYPE>"}
response = requests.post(
    "https://backend.noone.click/oauth${endpoint}",
    data=urllib.parse.urlencode(payload),
    auth=HTTPBasicAuth("<CLIENT_ID>", "<CLIENT_SECRET>"),
    headers={
        "Content-Type": "application/x-www-form-urlencoded"
    }
)
print(response)
` : authMethod === "Secret POST" ? `
import requests
import urllib.parse

payload = {
    "token": "<TOKEN>",
    "token_type": "<TOKEN_TYPE>",
    "client_id": "<CLIENT_ID>",
    "client_secret": "<CLIENT_SECRET>",
}
response = requests.post(
    "https://backend.noone.click/oauth${endpoint}",
    data=urllib.parse.urlencode(payload),
    headers={
        "Content-Type": "application/x-www-form-urlencoded"
    }
)
print(response)
` : authMethod === "Secret JWT" ? `
import jwt
import requests
import urllib.parse
from datetime import datetime, timedelta

jti = "<UNIQUE_JWT_TOKEN_ID>"
data = {
    "iss": "<CLIENT_ID>",
    "sub": "<CLIENT_ID>",
    "aud": "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    "jti": jti,
    "exp": datetime.timestamp(datetime.now() + timedelta(hours=1)),
}
encoded_jwt = jwt.encode(data, "<CLIENT_SECRET>", algorithm="HS256")
payload = {
    "token": "<TOKEN>",
    "token_type": "<TOKEN_TYPE>",
    "client_id": "<CLIENT_ID>",
    "client_assertion": encoded_jwt,
    "client_assetion_type": "urn:ietf:params:oauth:client-assertion-type:jwt-bearer",
}
response = requests.post(
    "https://backend.noone.click/oauth${endpoint}",
    data=urllib.parse.urlencode(payload),
    headers={
        "Content-Type": "application/x-www-form-urlencoded"
    }
)
print(response)
` : `
import jwt
import requests
import urllib.parse
from datetime import datetime, timedelta

jti = "<UNIQUE_JWT_TOKEN_ID>"
data = {
    "iss": "<CLIENT_ID>",
    "sub": "<CLIENT_ID>",
    "aud": "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    "jti": jti,
    "exp": datetime.timestamp(datetime.now() + timedelta(hours=1)),
}
encoded_jwt = jwt.encode(data, private_key, algorithm="RS256")
payload = {
    "token": "<TOKEN>",
    "token_type": "<TOKEN_TYPE>",
    "client_id": "<CLIENT_ID>",
    "client_assertion": encoded_jwt,
    "client_assetion_type": "urn:ietf:params:oauth:client-assertion-type:jwt-bearer"
}
response = requests.post(
    "https://backend.noone.click/oauth${endpoint}",
    data=urllib.parse.urlencode(payload),
    headers={
        "Content-Type": "application/x-www-form-urlencoded"
    }
)
print(response)
`;
}

// Code snippets to refresh tokens for Python
export function refreshPython(authMethod: string): string {
    return authMethod === "Secret Basic" ? `
import requests
import urllib.parse
from requests.auth import HTTPBasicAuth

payload = {"grant_type": "refresh_token", "token": "<TOKEN>"}
response = requests.post(
    "https://backend.noone.click/oauth/token",
    data=urllib.parse.urlencode(payload),
    auth=HTTPBasicAuth("<CLIENT_ID>", "<CLIENT_SECRET>"),
     headers={
        "Content-Type": "application/x-www-form-urlencoded"
    }
)
print(response)
` : authMethod === "Secret POST" ? `
import requests
import urllib.parse

payload = {
    "grant_type": "refresh_token",
    "token": "<TOKEN>",
    "client_id": "<CLIENT_ID>",
    "client_secret": "<CLIENT_SECRET>",
}
response = requests.post(
    "https://backend.noone.click/oauth/token",
    data=urllib.parse.urlencode(payload),
    headers={
        "Content-Type": "application/x-www-form-urlencoded"
    }
)
print(response)
` : authMethod === "Secret JWT" ? `
import jwt
import requests
import urllib.parse
from datetime import datetime, timedelta

jti = "<UNIQUE_JWT_TOKEN_ID>"
data = {
    "iss": "<CLIENT_ID>",
    "sub": "<CLIENT_ID>",
    "aud": "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    "jti": jti,
    "exp": datetime.timestamp(datetime.now() + timedelta(hours=1)),
}
encoded_jwt = jwt.encode(data, "<CLIENT_SECRET>", algorithm="HS256")
payload = {
    "grant_type": "refresh_token",
    "token": "<TOKEN>",
    "client_id": "<CLIENT_ID>",
    "client_assertion": encoded_jwt,
    "client_assetion_type": "urn:ietf:params:oauth:client-assertion-type:jwt-bearer",
}
response = requests.post(
    "https://backend.noone.click/oauth/token",
    data=urllib.parse.urlencode(payload),
    headers={
        "Content-Type": "application/x-www-form-urlencoded"
    }
)
print(response)
` : `
import jwt
import requests
import urllib.parse
from datetime import datetime, timedelta

jti = "<UNIQUE_JWT_TOKEN_ID>"
data = {
    "iss": "<CLIENT_ID>",
    "sub": "<CLIENT_ID>",
    "aud": "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    "jti": jti,
    "exp": datetime.timestamp(datetime.now() + timedelta(hours=1)),
}
encoded_jwt = jwt.encode(data, private_key, algorithm="RS256")
payload = {
     "grant_type": "refresh_token",
    "token": "<TOKEN>",
    "client_id": "<CLIENT_ID>",
    "client_assertion": encoded_jwt,
    "client_assetion_type": "urn:ietf:params:oauth:client-assertion-type:jwt-bearer"
}
response = requests.post(
    "https://backend.noone.click/oauth/token",
    data=urllib.parse.urlencode(payload),
    headers={
        "Content-Type": "application/x-www-form-urlencoded"
    }
)
print(response)
`;
}

// Code snippets for Rust
export function rustCode(endpoint: string, authMethod: string): string {
    return authMethod === "Secret Basic" ? `
use serde::{Serialize};
use reqwest::Client;

const TOKEN: &str = "<YOUR TOKEN>"
const TOKEN_TYPE: &str = "<Access / Refresh>"

let params: [(&str, &str); 2] = [("token_type", TOKEN_TYPE), ("token", TOKEN)];
let client = Client::new();
client.post('https://backend.noone.click/oauth${endpoint}')
    .basic_auth("<CLIENT_ID>", "<CLIENT_SECRET>")
    .form(&params)
    .send()
    .await?;
` : authMethod === "Secret POST" ? `
use serde::{Serialize};
use reqwest::Client;

const TOKEN: &str = "<TOKEN>"
const TOKEN_TYPE: &str = "<Access / Refresh>"

let params: [(&str, &str); 4] = [("token_type", TOKEN_TYPE), ("token", TOKEN),
                                   ("client_id", "<CLIENT_ID>"), ("client_secret", "<CLIENT_SECRET>")];
let client = Client::new();
client.post('https://backend.noone.click/oauth${endpoint}')
    .form(&params)
    .send()
    .await?;
` : authMethod === "Secret JWT" ? `
use serde::{Serialize, Deserialize};
use reqwest::Client;
use jsonwebtoken::{encode, Header};
use time::PrimitiveDateTime;

const TOKEN: &str = "<TOKEN>"
const TOKEN_TYPE: &str = "<Access / Refresh>"


#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    aud: String,
    exp: usize,
    jti: String,
    iss: String,
    sub: String,
}

let jti = "<UNIQUE_JWT_TOKEN_ID>";

let expires_at = time::OffsetDateTime::now_utc()
    .checked_add(1.hours());
let claims = Claims {
    iss: "<CLIENT_ID>",
    sub: "<CLIENT_ID>",
    aud: "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    jti: jti,
    expt: expires_at.unix_timestamp()
}

let encoded_jwt = encode(
    &Header::default(), 
    claims, 
    &EncodingKey::from_secret("<CLIENT_SECRET>".as_ref()))?;

let params: [(&str, &str); 5] = [("token_type", TOKEN_TYPE), ("token", TOKEN),
                                   ("client_id", "<CLIENT_ID>"),
                                   ("client_assertion", encoded_jwt.as_str()),
                                   ("client_assetion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer")];
let client = Client::new();
client.post('https://backend.noone.click/oauth${endpoint}')
    .form(&params)
    .send()
    .await?;
` : `
use serde::{Serialize, Deserialize};
use reqwest::Client;
use jsonwebtoken::{encode, Header, Algorithm};
use time::PrimitiveDateTime;

const TOKEN: &str = "<TOKEN>"
const TOKEN_TYPE: &str = "<Access / Refresh>"

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    aud: String,
    exp: usize,
    jti: String,
    iss: String,
    sub: String,
}
let jti = "<UNIQUE_JWT_TOKEN_ID>";

let expires_at = time::OffsetDateTime::now_utc()
    .checked_add(1.hours())?;
let claims = Claims {
    iss: "<CLIENT_ID>",
    sub: "<CLIENT_ID>",
    aud: "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    jti: jti,
    expt: expires_at.unix_timestamp()
}

let bytes = include_bytes!("privkey.pem");
let key = EncodingKey::from_rsa_pem(&bytes)?;
let header = Header::new(Algorithm::RS256);
let encoded_jwt = encode(&header, claims, &key)?;

let params: [(&str, &str); 5] = [("token_type", TOKEN_TYPE), ("token", TOKEN),
                                   ("client_id", "<CLIENT_ID>"),
                                   ("client_assertion", encoded_jwt.as_str()),
                                   ("client_assetion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer")];
let client = Client::new();
client.post('https://backend.noone.click/oauth${endpoint}')
    .form(&params)
    .send()
    .await?;
`;
}

// Code snippets to refresh tokens for Rust
export function refreshRust(authMethod: string): string {
    return authMethod === "Secret Basic" ? `
use reqwest::Client;

const TOKEN: &str = "<YOUR TOKEN>"

let params: [(&str, &str); 2] = [("grant_type", "refresh_token"), ("token", "<TOKEN>")];
let client = Client::new();
client.post('https://backend.noone.click/oauth/token')
    .basic_auth("<CLIENT_ID>", "<CLIENT_SECRET>")
    .form(&params)
    .send()
    .await?;
` : authMethod === "Secret POST" ? `
use reqwest::Client;

const TOKEN: &str = "<TOKEN>"

let params: [(&str, &str); 4] = [("grant_type", "refresh_token"), ("token", "<TOKEN>"),
                                ("client_id", "<CLIENT_ID>"), ("client_secret", "<CLIENT_SECRET>")];
let client = Client::new();
client.post('https://backend.noone.click/oauth/token')
    .form(&params)
    .send()
    .await?;
` : authMethod === "Secret JWT" ? `
use serde::{Serialize, Deserialize};
use reqwest::Client;
use jsonwebtoken::{encode, Header};
use time::PrimitiveDateTime;

const TOKEN: &str = "<TOKEN>"

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    aud: String,
    exp: usize,
    jti: String,
    iss: String,
    sub: String,
}
let jti = "<UNIQUE_JWT_TOKEN_ID>";

let expires_at = time::OffsetDateTime::now_utc()
    .checked_add(1.hours());
let claims = Claims {
    iss: "<CLIENT_ID>",
    sub: "<CLIENT_ID>",
    aud: "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    jti: jti,
    expt: expires_at.unix_timestamp()
}

let encoded_jwt = encode(
    &Header::default(), 
    claims, 
    &EncodingKey::from_secret("<CLIENT_SECRET>".as_ref()))?;

let params: [(&str, &str); 5] = [("grant_type", "refresh_token"), ("token", "<TOKEN>"),
                                ("client_id", "<CLIENT_ID>"), 
                                ("client_assertion", encoded_jwt.as_str()),
                                ("client_assetion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer")];
let client = Client::new();
client.post('https://backend.noone.click/oauth/token')
    .form(&params)
    .send()
    .await?;
` : `
use serde::{Serialize, Deserialize};
use reqwest::Client;
use jsonwebtoken::{encode, Header, Algorithm};
use time::PrimitiveDateTime;

const TOKEN: &str = "<TOKEN>"

#[derive(Debug, Serialize, Deserialize)]
struct Claims {
    aud: String,
    exp: usize,
    jti: String,
    iss: String,
    sub: String,
}

let jti = "<UNIQUE_JWT_TOKEN_ID>";

let expires_at = time::OffsetDateTime::now_utc()
    .checked_add(1.hours())?;
let claims = Claims {
    iss: "<CLIENT_ID>",
    sub: "<CLIENT_ID>",
    aud: "${process.env.NEXT_PUBLIC_HTTP_ADDRESS}/oauth/token",
    jti: jti,
    expt: expires_at.unix_timestamp()
}

let bytes = include_bytes!("privkey.pem");
let key = EncodingKey::from_rsa_pem(&bytes)?;
let header = Header::new(Algorithm::RS256);
let encoded_jwt = encode(&header, claims, &key)?;

let params: [(&str, &str); 5] = [("grant_type", "refresh_token"), ("token", "<TOKEN>"),
                                ("client_id", "<CLIENT_ID>"), 
                                ("client_assertion", encoded_jwt.as_str()),
                                ("client_assetion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer")];
let client = Client::new();
client.post('https://backend.noone.click/oauth/token')
    .form(&params)
    .send()
    .await?;
`;
}