const express = require('express');
const cors = require('cors');
const app = express();
const { createHash } = require('crypto');
var jwt = require('jsonwebtoken');
var jwksClient = require('jwks-rsa');
const crypto = require('crypto');
require('dotenv').config();
const { randomUUID } = require('crypto');

let users;

const corsOptions = {
  origin: '*',
  credentials: true,
  optionSuccessStatus: 200,
}

function hash_to_base64url(s) {
  return to_base64url(createHash('sha256')
    .update(s)
    .digest('base64')
  )
}

function to_base64url(s) {
  return s
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/, '')
    .replace(/ /g, '%20')
    .replace(/:/g, '%3A')
}


async function verifyToken(id_token) {
  var client = jwksClient({
    jwksUri: process.env.JWKS_URL
  });

  function getKey(header, callback) {
    client.getSigningKey(header.kid, function (err, key) {
      var signingKey = key.publicKey || key.rsaPublicKey;
      callback(null, signingKey);
    });
  }
  return new Promise((resolve, reject) =>
    jwt.verify(id_token, getKey, {}, (err, decoded) => err ? reject({}) :
      resolve(decoded))
  );
}

// Enable CORS for React frontend
app.use(cors(corsOptions));

app.get('/api/data', (req, res) => {
  const codeChallenge = hash_to_base64url(process.env.PKCE_ORIGINAL);
  let url = process.env.AUTH_URL + "?" + "client_id=" + process.env.CLIENT_ID;
  url += "&redirect_uri=" + process.env.REDIRECT_URI;
  url += "&state=" + process.env.STATE;
  url += "&nonce=" + process.env.NONCE;
  url += "&code_challenge=" + codeChallenge;
  url += "&code_challenge_method=S256";
  url += "&scope=" + to_base64url("openid name surname title gender date_of_birth email username photo phone address");
  url += "&id_scope=" + to_base64url("email username address");
  url += "&response_type=code";
  res.json({ authUrl: url });
});


// code source: https://stackoverflow.com/questions/75635389/secretorprivatekey-must-be-an-asymmetric-key-when-using-rs256
const formatKey = (key) => {
  return (
    '-----BEGIN PRIVATE KEY-----\n' +
    key
      .replace(/\\n/g, '\n')
      .replace(/-----BEGIN PRIVATE KEY-----/, '')
      .replace(/-----END PRIVATE KEY-----/, '')
      .replace(/\s+/g, '')
      .match(/.{1,64}/g)
      .join('\n') +
    '\n-----END PRIVATE KEY-----'
  );
};



app.get("/redirect", async (req, res) => {
  // Extract the code from the query parameters

  if (req.query.error) {
    const redirectUrl = `${process.env.FRONTEND_URL}?${querystring.stringify(req.query)}`;
    return res.redirect(redirectUrl);
  }
  const privateKey = formatKey(process.env.PRIVATE_KEY);

  var jwt_token = jwt.sign({jti: randomUUID()}, privateKey, {
    algorithm: 'RS256',
    expiresIn: '1h',
    audience: `${process.env.TOKEN_URL}`,
    issuer: process.env.CLIENT_ID,
    subject: process.env.CLIENT_ID,
});

  const body = new URLSearchParams();
  body.set("code", req.query.code);
  body.set("client_id", process.env.CLIENT_ID);
  body.set("grant_type", "authorization_code");
  body.set("client_assertion", jwt_token);
  body.set("redirect_uri", process.env.REDIRECT_URI);
  body.set("client_assertion_type", "urn:ietf:params:oauth:client-assertion-type:jwt-bearer");
  body.set("code_verifier", process.env.PKCE_ORIGINAL);

  const response = await fetch(`${process.env.TOKEN_URL}`, {
    method: "POST",
    body: body,
  });

  const data = await response.json();

  const userInfoRes = await fetch(`${process.env.USERINFO_URL}`, {
    method: "GET",
    headers: {
      "Content-Type": "application/json",
      "Authorization": `Bearer ${data.access_token}`
    },
  });

  const user_data = await userInfoRes.json();
  const token = await verifyToken(data.id_token).catch(err => { }) || {};

  if (!users) {
    users = new Map();
  }
  users.set(token.sub, {
    user_data: user_data,
    token_response: data,
    id_token_decoded: token,
  });

  // // navigate back to your client with the access token
  const redirectUrl = `${process.env.FRONTEND_URL}/about?id=${token.sub}`;
  res.redirect(redirectUrl);
});


app.get('/api/me/:id', async (req, res) => {
  res.json({
    user: users.get(req.params.id),
    key: process.env.PRIVATE_KEY
  });
});


app.listen(process.env.PORT || 1000, () => {
  console.log(`Server running on port ${process.env.PORT || 1000}`);
}); 
