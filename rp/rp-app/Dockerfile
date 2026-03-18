FROM node:22

WORKDIR /app

COPY package.json .

RUN npm install

RUN npm i -g serve

COPY . .


ENV PORT=5173
ENV HOSTNAME="0.0.0.0"

RUN npm run build


RUN npm run build

EXPOSE 5173

CMD [ "serve", "-s", "dist" ]