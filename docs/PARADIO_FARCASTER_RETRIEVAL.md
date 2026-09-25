# Paradio Farcaster cast references

Paradio can retrieve a public Farcaster cast by FID and message hash. The cast is a discovery reference only; this endpoint does not download audio, confirm artist ownership, measure listening, or issue PARA.

Configure the Snapchain HTTP API before starting the bridge:

```sh
export PARADIO_SNAPCHAIN_URL="http://127.0.0.1:3381"
```

The value should be the base URL of a trusted Snapchain API. When unset or blank, the cast endpoint returns `503 Service Unavailable`.

```http
GET /api/farcaster/casts/{fid}/{hash}
```

The bridge accepts a positive FID and a 20-byte hex message hash, requests `/v1/castById`, and checks that the returned FID and hash match the request and that the message is a cast-add. The response contains `fid`, `hash`, `text`, and URL embeds. It does not follow those URLs. Requests time out after five seconds and responses are capped at 256 KiB.

The cast and its FID/hash are public Farcaster data. The configured Snapchain provider can observe each requested FID/hash and the bridge server's network address; a local trusted Snapchain endpoint keeps that lookup at the operator's node. Playback through an external media host will separately expose the listener's network address and request time to that host.

There is no FID-to-Fuego wallet link in this adapter. A future payout link must verify Farcaster identity and a separate, one-use Fuego wallet-control signature. Keep that association private and do not write FIDs, cast hashes, or identity-link events into public transaction metadata.
