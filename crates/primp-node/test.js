'use strict';

const primp = require('./index.js');

async function main() {
  // Client-level options object
  const client = new primp.Client({ impersonate: 'chrome_146' });
  console.log('Client created');

  // async GET
  const res = await client.get('https://httpbin.org/get');
  console.log('GET status:', res.status);
  console.log('GET url:', res.url);
  console.log('GET encoding:', res.encoding);
  console.log('GET text length:', res.text().length);
  console.log('GET json keys:', Object.keys(res.json()).slice(0, 3));
  console.log('GET header keys:', Object.keys(res.headers).slice(0, 5));

  // query params + headers
  const res2 = await client.get('https://httpbin.org/get', {
    params: { a: '1', b: '2' },
    headers: { 'X-Test': 'yes' },
  });
  const parsed = res2.json();
  console.log('params echoed:', parsed.args);
  console.log('header echoed:', parsed.headers['X-Test']);

  // POST json
  const res3 = await client.post('https://httpbin.org/post', {
    json: { hello: 'world' },
  });
  console.log('POST json echoed:', res3.json().json);

  // POST form data
  const res4 = await client.post('https://httpbin.org/post', {
    data: { a: '1', b: '2' },
  });
  console.log('POST form echoed:', res4.json().form);

  // PUT with raw content
  const res5 = await client.put('https://httpbin.org/put', {
    content: Buffer.from('raw-body'),
  });
  console.log('PUT raw echoed:', res5.json().data);

  // HEAD / OPTIONS / DELETE
  const res6 = await client.head('https://httpbin.org/get');
  console.log('HEAD status:', res6.status, 'body length:', res6.body.length);
  const res7 = await client.options('https://httpbin.org/get');
  console.log('OPTIONS status:', res7.status);
  const res8 = await client.delete('https://httpbin.org/delete');
  console.log('DELETE status:', res8.status);

  // client-level cookies + auth
  const authed = new primp.Client({ auth: ['user', 'pass'] });
  const res9 = await authed.get('https://httpbin.org/basic-auth/user/pass', {
    auth: ['user', 'pass'],
  });
  console.log('basic auth status:', res9.status);

  // module-level sync helper
  const res10 = primp.get('https://httpbin.org/get', { impersonate: 'chrome_146' });
  console.log('sync get status:', res10.status);

  console.log('ALL OK');
}

main().catch((e) => {
  console.error('FAILED:', e);
  process.exit(1);
});
