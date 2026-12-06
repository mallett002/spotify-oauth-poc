# spotify-oauth-poc

A small cli that implements OAuth 2.0 with Spotify

[Spotify documentation](https://developer.spotify.com/documentation/web-api/tutorials/code-pkce-flow)

## How it works

1. Starts a local HTTP server.
2. Opens Spotify's authorization page in the browser.
3. User logs in and grants permission.
4. Spotify redirects to the local callback endpoint with an authorization code.
5. Exchange the code for an access token.
6. Use the token to call Spotify's API and retrieve user data.


![Project Screenshot](assets/spotify_oauth_flow.png)
