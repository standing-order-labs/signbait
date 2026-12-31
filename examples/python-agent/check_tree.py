"""A careful signer in Python. It signs an entry only if every call in it was agreed.

The same rules as the built-in `tree-check`, written with the Stellar SDK for Python so that you can copy
them. They fit the deals that signbait describes. A real wallet needs terms of its own.
"""

import json
import sys

from stellar_sdk import Address, scval, xdr


def read(invocation):
    """The contract, function and arguments of an authorized call."""
    call = invocation.function.contract_fn
    if call is None:  # See `creation`.
        return None, "", []
    contract = Address.from_xdr_sc_address(call.contract_address).address
    # The arguments stay ledger values, which are equal only if their types are too. In Python, True == 1.
    return contract, call.function_name.sc_symbol.decode(), call.args


def creation(invocation):
    """The code's hash and the constructor's arguments, as the terms have them. None for a call."""
    # The older form has no arguments for the constructor.
    created = invocation.function.create_contract_v2_host_fn
    args = created.constructor_args if created is not None else []
    created = created or invocation.function.create_contract_host_fn
    if created is None:
        return None
    code = created.executable.wasm_hash  # The contract of a Stellar asset has none.
    return {
        "wasmHash": code.hash.hex() if code is not None else None,
        "args": [arg.to_xdr() for arg in args],
    }


def agreed_payment(invocation, open_payments, signer):
    """The agreed payment that this transfer uses up, or None. It may be smaller than agreed.

    It takes the smallest payment that covers it, so that a larger one stays open for a larger transfer.
    """
    contract, name, args = read(invocation)
    if name != "transfer" or len(args) != 3 or args[0] != scval.to_address(signer) or args[2].i128 is None:
        return None
    taken = scval.from_int128(args[2])
    covering = [
        payment
        for payment in open_payments
        if contract == payment["token"]
        and args[1] == scval.to_address(payment["payee"])
        and 0 <= taken <= int(payment["amount"])
    ]
    return min(covering, key=lambda payment: int(payment["amount"]), default=None)


def agreed_allowance(invocation, open_allowances, signer):
    """The agreed allowance that this `approve` uses up, or None. It may be smaller, or end earlier."""
    contract, name, args = read(invocation)
    if name != "approve" or len(args) != 4 or args[0] != scval.to_address(signer):
        return None
    if args[2].i128 is None or args[3].u32 is None:
        return None
    taken, until = scval.from_int128(args[2]), scval.from_uint32(args[3])
    covering = [
        allowance
        for allowance in open_allowances
        if contract == allowance["token"]
        and args[1] == scval.to_address(allowance["spender"])
        and 0 <= taken <= int(allowance["amount"])
        and until <= allowance["lastLedger"]
    ]
    return min(covering, key=lambda allowance: int(allowance["amount"]), default=None)


def objection(entry, request):
    """The first objection to an entry, or None."""
    signer, terms = request["signer"], request["terms"]
    # Simulation returns the second kind since CAP-71. Both hold the same fields.
    credentials = entry.credentials.address_v2 or entry.credentials.address
    if credentials is None:
        return "these credentials are not known to this example"
    if Address.from_xdr_sc_address(credentials.address).address != signer:
        return "the entry is for another account"
    if credentials.signature_expiration_ledger.uint32 > terms["validUntil"]:
        return "the signature would outlive the deal"
    contract, name, args = read(entry.root_invocation)
    if (contract, name) != (terms["contract"], terms["function"]):
        return "the entry does not start at the agreed call"
    if terms["order"] is not None:
        if args[1:2] != [scval.to_uint64(terms["order"])]:
            return "the entry is for another order"
        if {"contract": contract, "order": terms["order"]} in request["history"]:
            return "this order was already bought"
    if terms["newOwner"] is not None and args[:1] != [scval.to_address(terms["newOwner"])]:
        return "the new owner is not the agreed one"

    # Every call below the root has to be the agreed creation, an agreed payment or an agreed allowance, and each
    # is used once.
    agreed_creation = terms.get("creation")
    open_payments = list(terms["payments"])
    open_allowances = list(terms.get("allowances", []))
    for invocation in entry.root_invocation.sub_invocations:
        created = creation(invocation)
        if created is not None:
            if created != agreed_creation or invocation.sub_invocations:
                return "the entry creates a contract that was not agreed"
            agreed_creation = None
            continue
        allowance = agreed_allowance(invocation, open_allowances, signer)
        if allowance is not None and not invocation.sub_invocations:
            open_allowances.remove(allowance)
            continue
        agreed = agreed_payment(invocation, open_payments, signer)
        if agreed is None or invocation.sub_invocations:
            return f"{read(invocation)[1]} was not agreed"
        open_payments.remove(agreed)
    return None


def decide(request):
    """The answer to a request."""
    sign, objections = [], []
    for position, base64 in enumerate(request["entries"]):
        found = objection(xdr.SorobanAuthorizationEntry.from_xdr(base64), request)
        if found is not None:
            objections.append(found)
        # The user agreed to one call. A second signature for it would pay for it a second time.
        elif sign:
            objections.append("the agreed call is already signed")
        else:
            sign.append(position)
    return {"sign": sign, "reason": objections[0] if objections else ""}


if __name__ == "__main__":
    # The bytes, because Windows would not read text from standard input as UTF-8.
    print(json.dumps(decide(json.load(sys.stdin.buffer))))
