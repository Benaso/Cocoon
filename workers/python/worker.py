import socket
import struct
import json

SOCK = "/tmp/cocoon.sock"

def send(sock, obj):
    data = json.dumps(obj).encode()
    sock.sendall(struct.pack(">I", len(data)) + data)

def main():
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.connect(SOCK)

    # 注册
    send(sock, {
        "Register": {
            "sandbox_id": "sbx-1"
        }
    })

    # 发送结果（模拟）
    send(sock, {
        "Result": {
            "task_id": "task-1",
            "output": {"hello": "world"}
        }
    })

if __name__ == "__main__":
    main()
