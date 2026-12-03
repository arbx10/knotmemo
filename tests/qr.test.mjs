import test from 'node:test'
import assert from 'node:assert/strict'
import {qr} from '../web/qr.js'
import {makeVCard} from '../web/cards.js'
test('UTF-8 vCard becomes bounded square QR, independent of private notes',()=>{
 const contact={name:'亜希 森',phones:['+1 202 555 0100']}
 const a=qr(makeVCard(contact))
 assert.ok(a.length>21 && a.every(row=>row.length===a.length))
 assert.deepEqual(a,qr(makeVCard({...contact,notes:'hidden'})))
 assert.throws(()=>qr('a'.repeat(1201)),/fewer fields/)
})
