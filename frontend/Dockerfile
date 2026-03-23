FROM node:20-alpine

WORKDIR /frontend

COPY . .

WORKDIR /frontend

RUN npm install -g npm@11.2.0

RUN npm install --force

ENV NODE_ENV=production
ENV PORT=3000
ENV HOSTNAME="0.0.0.0"
ENV NEXT_PUBLIC_HTTP_ADDRESS=http://127.0.0.1:8000
ENV NEXT_PUBLIC_HKDF_SALT=HJcQmwvNkcFrMFCXfYTfYg0kb6ySbjEA
ENV NEXT_PUBLIC_HKDF_INFO=x4T4mTNhlN15zN3e

RUN npm run build

EXPOSE 3000

CMD [ "npm", "start" ]
