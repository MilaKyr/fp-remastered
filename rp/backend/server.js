const express = require('express');
const cors = require('cors');
const app = express();
const { createHash } = require('crypto');
var jwt = require('jsonwebtoken');
var jwksClient = require('jwks-rsa');
const crypto = require('crypto');
require('dotenv').config();

let users;

const corsOptions ={
   origin:'*', 
   credentials:true,
   optionSuccessStatus:200,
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

  function getKey(header, callback){
    client.getSigningKey(header.kid, function(err, key) {
      var signingKey = key.publicKey || key.rsaPublicKey;
      callback(null, signingKey);
    });
  }
return new Promise((resolve,reject) =>
  jwt.verify(id_token, getKey, {}, (err,decoded) => err ? reject({}) : 
                                                  resolve(decoded))
);
}

// Enable CORS for React frontend
app.use(cors(corsOptions));

app.get('/api/data', (req, res) => {
  const codeChallenge = hash_to_base64url(process.env.PKCE_ORIGINAL);
  let url = process.env.AUTH_URL + "client_id=" + process.env.CLIENT_ID;
  url += "&redirect_uri=" + process.env.REDIRECT_URI;
  url += "&state=" + process.env.STATE;
  url += "&nonce=" + process.env.NONCE;
  url += "&code_challenge=" + codeChallenge;
  url += "&code_challenge_method=S256";
  url += "&scope=" + to_base64url("open_id name surname title gender date_of_birth email username photo phone address");
  url += "&id_scope=" + to_base64url("email username address");
  url += "&response_type=code";
  res.json({authUrl: url});
});



app.get("/redirect", async (req, res) => {
  // Extract the code from the query parameters
  const code = req.query.code;
    console.log("code", code, process.env.TOKEN_URL);
  const body = JSON.stringify({
      code: req.query.code,
      client_id: process.env.CLIENT_ID,
      client_secret: process.env.CLIENT_SECRET,
      redirect_uri: process.env.REDIRECT_URI,
      grant_type: "authorization_code",
      code_verifier: process.env.PKCE_ORIGINAL,
    });
    console.log("body", body);
  const response = await fetch(`${process.env.TOKEN_URL}`, {
    method: "POST",
    headers: {
      "Content-Type": "application/json",
    },
    body: body,
  });
  console.log("response", response.status_code);
  const data = await response.json();
  console.log("token data", data);

   const userInfoRes = await fetch(`${process.env.USERINFO_URL}`, {
    method: "GET",
    headers: {
      "Content-Type": "application/json",
      "Authorization": `Bearer ${data.access_token}`
    },
  });

  const user_data = await userInfoRes.json();
  console.log("user_data", user_data);
  const token = await verifyToken(data.id_token).catch(err => {}) || {};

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
      user: users.get(req.params.id)
    });
});

app.listen(1000, () => {
  console.log('Server running on port 1000');
}); 
