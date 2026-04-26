import json
import socket
import struct
import sys
import uuid


def send_frame(sock, obj):
    data = json.dumps(obj).encode("utf-8")
    sock.sendall(struct.pack(">I", len(data)) + data)


def recv_frame(sock):
    header = sock.recv(4)
    if not header:
        raise RuntimeError("daemon closed connection")

    length = struct.unpack(">I", header)[0]
    data = b""
    while len(data) < length:
        chunk = sock.recv(length - len(data))
        if not chunk:
            raise RuntimeError("unexpected EOF")
        data += chunk

    return json.loads(data.decode("utf-8"))


def main():
    socket_path = sys.argv[1] if len(sys.argv) > 1 else "/tmp/cocoon.sock"
    payload = json.loads(sys.argv[2]) if len(sys.argv) > 2 else {"message": "hello cocoon"}

    request = {
        "SubmitTask": {
            "task_id": f"task-{uuid.uuid4()}",
            "task_type": "echo",
            "payload": payload,
            "timeout_ms": 30000,
        }
    }

    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.connect(socket_path)
    send_frame(sock, request)
    print(json.dumps(recv_frame(sock), indent=2))


if __name__ == "__main__":
    main()
