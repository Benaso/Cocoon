import socket
import struct
import json
import time

SOCK = "/tmp/cocoon.sock"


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
    print(f"worker received task payload: {payload}")
    time.sleep(0.2)
    return {
        "echo": payload,
        "status": "ok",
        "worker": "python"
    }


def main():
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.connect(SOCK)

    # 第一步：注册
    send(sock, {
        "Register": {
            "sandbox_id": "sbx-1"
        }
    })

    print("worker registered, waiting for tasks...")

    # 第二步：进入长循环，等待 daemon 下发任务
    while True:
        msg = recv(sock)
        if msg is None:
            print("daemon closed connection")
            break

        if "RunTask" in msg:
            run_task = msg["RunTask"]
            task_id = run_task["task_id"]
            payload = run_task["payload"]

            output = handle_task(payload)

            send(sock, {
                "Result": {
                    "task_id": task_id,
                    "output": output
                }
            })
        else:
            print(f"unknown message: {msg}")


if __name__ == "__main__":
    main()
