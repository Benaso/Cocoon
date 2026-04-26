import os
import socket
import struct
import json
import time

SOCK = os.environ["COCOON_SOCKET"]
SANDBOX_ID = os.environ["COCOON_SANDBOX_ID"]


def send(sock, obj):
    data = json.dumps(obj).encode("utf-8")
    sock.sendall(struct.pack(">I", len(data)) + data)


def recv(sock):
    header = sock.recv(4)
    if not header:
        return None

    length = struct.unpack(">I", header)[0]
    data = b""
    while len(data) < length:
        chunk = sock.recv(length - len(data))
        if not chunk:
            raise RuntimeError("unexpected EOF")
        data += chunk

    return json.loads(data.decode("utf-8"))


def handle_task(payload):
    print(f"[{SANDBOX_ID}] received task payload: {payload}")
    time.sleep(0.2)
    return {
        "echo": payload,
        "status": "ok",
        "worker": "python",
        "sandbox_id": SANDBOX_ID,
    }


def main():
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.connect(SOCK)

    send(sock, {
        "RegisterWorker": {
            "sandbox_id": SANDBOX_ID,
            "worker_pid": os.getpid(),
            "protocol_version": 1
        }
    })

    print(f"[{SANDBOX_ID}] registered, waiting for tasks...")

    while True:
        msg = recv(sock)
        if msg is None:
            print(f"[{SANDBOX_ID}] daemon closed connection")
            break

        if "RunTask" in msg:
            run_task = msg["RunTask"]
            task_id = run_task["task_id"]
            payload = run_task["payload"]

            send(sock, {
                "TaskStarted": {
                    "task_id": task_id
                }
            })

            output = handle_task(payload)

            send(sock, {
                "TaskResult": {
                    "task_id": task_id,
                    "output": output,
                    "error": None
                }
            })
        else:
            print(f"[{SANDBOX_ID}] unknown message: {msg}")


if __name__ == "__main__":
    main()
