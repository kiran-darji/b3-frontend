+++
title = "Homelab cluster: a home for my sensor data"
date = 2026-12-17
summary = "My first project: the central server for a home monitoring system built from Arduinos, running Kubernetes on Raspberry Pis, starting with one that had just 1 GB of RAM."
tags = ["homelab", "kubernetes", "raspberry-pi", "iot", "grafana"]
+++

The [homelab-cluster](https://github.com/kiran-darji/homelab-cluster) repo was
my first real project. I want to monitor my home with IoT sensors built on
[Arduinos](https://www.arduino.cc/), and before building any of them I needed somewhere for their
readings to go: a central server to collect the data, store it and show it as
graphs.

## Starting small (too small)

The whole server started as a single **[Raspberry Pi](https://www.raspberrypi.com/) with 1 GB of RAM**, and
running Kubernetes on it was a stretch. It did run: the cluster came up, the
pods started and the metrics flowed in. It only just managed, though.
Everything stayed up right until I opened [Grafana](https://grafana.com/) in my browser, and then the
Pi ran out of memory and ground to a halt.

1 GB simply wasn't enough, so I added a **[Raspberry Pi 5](https://www.raspberrypi.com/products/raspberry-pi-5/) with 4 GB of RAM** to
the cluster. That gave it the headroom it needed, but the Pi 5 wasn't cheap,
and buying more of them every time the cluster needs to grow isn't
sustainable. So I have a backup plan for adding more capacity on a budget.
Watch out for future posts explaining what that is.

## What's in the repo

The stack runs on [k3s](https://k3s.io/), a lightweight [Kubernetes](https://kubernetes.io/)
distribution, and is built from official, publicly available container images.
It started life as a single [Docker Compose](https://docs.docker.com/compose/) file and was later moved to k3s so
that more devices can join the cluster.

- **[Mosquitto](https://mosquitto.org/)**: an [MQTT](https://mqtt.org/) broker, with username and password authentication,
  ready for the Arduinos and other devices to publish their readings to.
- **[Telegraf](https://www.influxdata.com/time-series-platform/telegraf/)**: collects metrics from the broker, the nodes, the pods and the
  services themselves, and writes them to InfluxDB.
- **[InfluxDB](https://www.influxdata.com/products/influxdb/)**: the time-series database where everything is stored.
- **[node-exporter](https://github.com/prometheus/node_exporter)**: runs on every node and reports its CPU, memory,
  temperature, disks and network.
- **Grafana**: the dashboards, [provisioned as code](https://github.com/kiran-darji/homelab-cluster/tree/main/grafana/provisioning/dashboards). Five ship with the repo:
  a cluster overview, a per-node view, a per-pod view, the health of the stack
  itself, and the raw MQTT test messages.

There are no IoT devices or other applications on the cluster yet, so for now
the metrics flowing in are only about the cluster itself: cluster, host, pod
and container level information.

Around that are the parts that make it easy to run:

- [`k8s/`](https://github.com/kiran-darji/homelab-cluster/tree/main/k8s): the Kubernetes manifests, one file per service.
- [`grafana/`](https://github.com/kiran-darji/homelab-cluster/tree/main/grafana), [`telegraf/`](https://github.com/kiran-darji/homelab-cluster/tree/main/telegraf) and [`mosquitto/`](https://github.com/kiran-darji/homelab-cluster/tree/main/mosquitto): each service's configuration and,
  for Grafana, the dashboard JSON.
- A [`Justfile`](https://github.com/kiran-darji/homelab-cluster/blob/main/Justfile) (for [just](https://github.com/casey/just)) with commands to bring the stack up, reload the configuration,
  view logs, create InfluxDB buckets and publish test MQTT messages.
- A [README](https://github.com/kiran-darji/homelab-cluster#readme) that covers [installing k3s](https://github.com/kiran-darji/homelab-cluster#installing-k3s), the firewall rules,
  [adding a new device](https://github.com/kiran-darji/homelab-cluster#adding-a-new-device) to the cluster (including
  [Alpine](https://alpinelinux.org/) and [postmarketOS](https://postmarketos.org/) devices) and
  [troubleshooting](https://github.com/kiran-darji/homelab-cluster#troubleshooting).

New devices are picked up automatically: node-exporter and the per-node
Telegraf run on every node, and the central Telegraf finds them through the
Kubernetes API, so joining a node needs no config changes.

## What's next

The next major upgrade is adding an **SSD**. At the moment everything,
InfluxDB included, lives on an SD card, which is slow and wears out under
constant writes. Moving the storage onto an SSD should make the whole cluster
faster and much more durable.
