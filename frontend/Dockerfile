FROM node:24-alpine
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
EXPOSE 5174
# The Vite dev server; the compose file sets BACKEND_URL so that /api is proxied to the back end.
CMD ["npm", "run", "dev"]
