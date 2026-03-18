FROM node:20.9.0-bullseye-slim

WORKDIR /app

COPY . .

COPY .env .env

ENV PORT=8080
ENV HOSTNAME="0.0.0.0"

RUN npm install

EXPOSE 8080

CMD "node" "server.js"