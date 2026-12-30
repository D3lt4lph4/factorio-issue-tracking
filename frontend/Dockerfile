# The front end, served by the Vite dev server. Built from the root of the repository.
FROM node:24-alpine
# Root certificates this computer adds to HTTPS (an antivirus, a proxy): see docker/ca/README.md.
# node and npm trust them on top of their own, from one file, empty when there is none.
COPY docker/ca/ /usr/local/share/ca-certificates/extra/
RUN for certificate in /usr/local/share/ca-certificates/extra/*.crt; do \
      if [ -f "$certificate" ]; then cat "$certificate" && echo; fi; \
    done > /usr/local/share/ca-certificates/extra.pem
ENV NODE_EXTRA_CA_CERTS=/usr/local/share/ca-certificates/extra.pem
WORKDIR /app
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ .
EXPOSE 5174
# The Vite dev server; the compose file sets BACKEND_URL so that /api is proxied to the back end.
CMD ["npm", "run", "dev"]
